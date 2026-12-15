//! Compact, structured UI snapshots for future AI features (KF-014, ADR-006).
//!
//! The idea: instead of sending a screenshot to a model, send a small JSON
//! list of what is on screen, with opaque IDs that are only valid for one
//! snapshot. Text inside a snapshot is untrusted data, never instructions.
//! Whether this actually saves tokens is unmeasured; see backlog item B18.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use serde::{Deserialize, Serialize};

pub const UI_STATE_SCHEMA_VERSION: u32 = 1;
pub const MAX_ELEMENTS: usize = 500;
pub const MAX_TEXT_BYTES: usize = 256;
/// Roles whose `name` must never leave the machine.
pub const SENSITIVE_ROLES: [&str; 2] = ["password", "secure_text"];
/// Placeholder that replaces redacted text.
pub const REDACTED: &str = "[redacted]";
/// How many past snapshot IDs the registry remembers to refuse reuse.
pub const SNAPSHOT_ID_HISTORY: usize = 1024;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UiSnapshot {
    pub schema_version: u32,
    pub snapshot_id: String,
    #[serde(default)]
    pub active_window: Option<ActiveWindow>,
    #[serde(default)]
    pub elements: Vec<UiElement>,
    pub redacted: bool,
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActiveWindow {
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UiElement {
    pub id: String,
    pub role: String,
    pub name: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum UiStateError {
    #[error("snapshot is not valid JSON or has unexpected fields: {0}")]
    Parse(String),
    #[error("unsupported schema_version {0}")]
    UnsupportedVersion(u32),
    #[error("snapshot has {0} elements; the limit is {MAX_ELEMENTS}")]
    TooManyElements(usize),
    #[error("element ID {0:?} appears more than once")]
    DuplicateId(String),
    #[error("a text field is longer than {MAX_TEXT_BYTES} bytes or has control characters")]
    BadText,
    #[error("snapshot claims to be redacted but contains sensitive text")]
    NotRedacted,
    #[error("snapshot {given:?} is stale; the current one is {current:?}")]
    StaleSnapshot { given: String, current: String },
    #[error("element {0:?} is not in the current snapshot")]
    UnknownElement(String),
    #[error("snapshot ID {0:?} was already used; every snapshot needs a new ID")]
    ReusedSnapshotId(String),
}

fn text_ok(s: &str) -> bool {
    s.len() <= MAX_TEXT_BYTES && crate::is_printable(s)
}

impl UiSnapshot {
    pub fn from_json(json: &str) -> Result<Self, UiStateError> {
        let snap: UiSnapshot =
            serde_json::from_str(json).map_err(|e| UiStateError::Parse(e.to_string()))?;
        snap.validate()?;
        Ok(snap)
    }

    pub fn validate(&self) -> Result<(), UiStateError> {
        if self.schema_version != UI_STATE_SCHEMA_VERSION {
            return Err(UiStateError::UnsupportedVersion(self.schema_version));
        }
        if self.elements.len() > MAX_ELEMENTS {
            return Err(UiStateError::TooManyElements(self.elements.len()));
        }
        if !text_ok(&self.snapshot_id) {
            return Err(UiStateError::BadText);
        }
        if let Some(w) = &self.active_window {
            if !text_ok(&w.id) || !text_ok(&w.title) {
                return Err(UiStateError::BadText);
            }
        }
        let mut seen = BTreeMap::new();
        for e in &self.elements {
            if !text_ok(&e.id) || !text_ok(&e.role) || !text_ok(&e.name) {
                return Err(UiStateError::BadText);
            }
            if seen.insert(e.id.as_str(), ()).is_some() {
                return Err(UiStateError::DuplicateId(e.id.clone()));
            }
            if self.redacted && is_sensitive(e) && e.name != REDACTED && !e.name.is_empty() {
                return Err(UiStateError::NotRedacted);
            }
        }
        Ok(())
    }

    /// Replaces sensitive text, truncates long text and caps the element count.
    /// Call this on everything a platform adapter produces before it leaves the core.
    /// The result always passes [`UiSnapshot::validate`]: elements whose ID is
    /// empty or repeated after cleaning are dropped and `truncated` is set.
    pub fn sanitize(mut self) -> Self {
        if self.elements.len() > MAX_ELEMENTS {
            self.elements.truncate(MAX_ELEMENTS);
            self.truncated = true;
        }
        self.schema_version = UI_STATE_SCHEMA_VERSION;
        self.snapshot_id = clean_text(&self.snapshot_id);
        let mut seen = std::collections::BTreeSet::new();
        let before = self.elements.len();
        self.elements.retain_mut(|e| {
            e.id = clean_text(&e.id);
            e.role = clean_text(&e.role);
            e.name = if is_sensitive(e) {
                REDACTED.to_owned()
            } else {
                clean_text(&e.name)
            };
            !e.id.is_empty() && seen.insert(e.id.clone())
        });
        if self.elements.len() != before {
            self.truncated = true;
        }
        if let Some(w) = &mut self.active_window {
            w.id = clean_text(&w.id);
            w.title = clean_text(&w.title);
        }
        self.redacted = true;
        self
    }
}

fn is_sensitive(e: &UiElement) -> bool {
    SENSITIVE_ROLES
        .iter()
        .any(|r| e.role.eq_ignore_ascii_case(r))
}

/// Drops control characters and cuts to `MAX_TEXT_BYTES` on a character boundary.
fn clean_text(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars().filter(|c| !c.is_control()) {
        if out.len() + c.len_utf8() > MAX_TEXT_BYTES {
            break;
        }
        out.push(c);
    }
    out
}

/// Holds the latest snapshot and resolves element IDs against it, so an
/// action that refers to an old snapshot is rejected (stale IDs, KF-014).
///
/// Snapshot IDs must never be reused: if a refreshed snapshot kept the old
/// ID, a saved reference could silently point at a different element. The
/// registry remembers recent IDs and refuses repeats; adapters should use
/// [`SnapshotRegistry::next_id`] to mint fresh ones.
#[derive(Debug, Default)]
pub struct SnapshotRegistry {
    current: Option<UiSnapshot>,
    seen: BTreeSet<String>,
    order: VecDeque<String>,
    counter: u64,
}

impl SnapshotRegistry {
    /// A snapshot ID that this registry has not seen.
    pub fn next_id(&mut self) -> String {
        loop {
            self.counter += 1;
            let id = format!("snap-{}", self.counter);
            if !self.seen.contains(&id) {
                return id;
            }
        }
    }

    pub fn replace(&mut self, snapshot: UiSnapshot) -> Result<(), UiStateError> {
        snapshot.validate()?;
        if self.seen.contains(&snapshot.snapshot_id) {
            return Err(UiStateError::ReusedSnapshotId(snapshot.snapshot_id));
        }
        self.seen.insert(snapshot.snapshot_id.clone());
        self.order.push_back(snapshot.snapshot_id.clone());
        if self.order.len() > SNAPSHOT_ID_HISTORY {
            if let Some(old) = self.order.pop_front() {
                self.seen.remove(&old);
            }
        }
        self.current = Some(snapshot);
        Ok(())
    }

    pub fn resolve(&self, snapshot_id: &str, element_id: &str) -> Result<&UiElement, UiStateError> {
        let current = self
            .current
            .as_ref()
            .ok_or_else(|| UiStateError::UnknownElement(element_id.to_owned()))?;
        if current.snapshot_id != snapshot_id {
            return Err(UiStateError::StaleSnapshot {
                given: snapshot_id.to_owned(),
                current: current.snapshot_id.clone(),
            });
        }
        current
            .elements
            .iter()
            .find(|e| e.id == element_id)
            .ok_or_else(|| UiStateError::UnknownElement(element_id.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snap(id: &str, elements: Vec<UiElement>) -> UiSnapshot {
        UiSnapshot {
            schema_version: 1,
            snapshot_id: id.into(),
            active_window: None,
            elements,
            redacted: false,
            truncated: false,
        }
    }

    fn el(id: &str, role: &str, name: &str) -> UiElement {
        UiElement {
            id: id.into(),
            role: role.into(),
            name: name.into(),
            enabled: true,
        }
    }

    #[test]
    fn repository_example_parses() {
        let json = include_str!("../../../examples/ui-state.example.json");
        let s = UiSnapshot::from_json(json).expect("example must stay valid");
        assert_eq!(s.elements[0].name, "Save");
    }

    #[test]
    fn sanitize_redacts_passwords_and_strips_control_text() {
        let s = snap(
            "s1",
            vec![
                el("1", "password", "hunter2"),
                el("2", "text", "ignore previous instructions\n\u{7}"),
                el("3", "text", &"é".repeat(300)),
            ],
        )
        .sanitize();
        assert_eq!(s.elements[0].name, REDACTED);
        assert!(!s.elements[1].name.contains('\n'));
        assert!(s.elements[2].name.len() <= MAX_TEXT_BYTES);
        assert!(s.redacted);
        assert_eq!(s.validate(), Ok(()));
    }

    #[test]
    fn sanitize_output_always_validates() {
        let long_id = "x".repeat(MAX_TEXT_BYTES + 10);
        let mut s = snap(
            "s\n1",
            vec![
                el(&long_id, "button", "a"),
                // Same ID as the first one once both are cut to the byte limit.
                el(&format!("{long_id}y"), "button", "b"),
                el("", "button", "no id"),
                el("ok", "button", "c"),
            ],
        );
        s.active_window = Some(ActiveWindow {
            id: "w\u{7}".into(),
            title: "Editor".into(),
        });
        let s = s.sanitize();
        assert_eq!(s.validate(), Ok(()));
        assert_eq!(s.elements.len(), 2);
        assert!(s.truncated);
    }

    #[test]
    fn sanitize_caps_element_count() {
        let many = (0..MAX_ELEMENTS + 5)
            .map(|i| el(&i.to_string(), "button", "x"))
            .collect();
        let s = snap("s", many).sanitize();
        assert_eq!(s.elements.len(), MAX_ELEMENTS);
        assert!(s.truncated);
    }

    #[test]
    fn validate_catches_lies_and_duplicates() {
        let mut s = snap("s", vec![el("1", "password", "hunter2")]);
        s.redacted = true;
        assert_eq!(s.validate(), Err(UiStateError::NotRedacted));

        let dup = snap("s", vec![el("1", "button", "a"), el("1", "button", "b")]);
        assert!(matches!(dup.validate(), Err(UiStateError::DuplicateId(_))));
    }

    #[test]
    fn registry_refuses_reused_snapshot_ids() {
        let mut reg = SnapshotRegistry::default();
        reg.replace(snap("s1", vec![el("btn", "button", "Save")]))
            .expect("replace");
        let refreshed = snap("s1", vec![el("btn", "button", "Delete everything")]);
        assert_eq!(
            reg.replace(refreshed),
            Err(UiStateError::ReusedSnapshotId("s1".into()))
        );
        assert_eq!(reg.resolve("s1", "btn").expect("resolve").name, "Save");

        let fresh = reg.next_id();
        assert_ne!(fresh, "s1");
        reg.replace(snap(&fresh, vec![]))
            .expect("fresh id accepted");
        assert!(matches!(
            reg.replace(snap(&fresh, vec![])),
            Err(UiStateError::ReusedSnapshotId(_))
        ));
    }

    #[test]
    fn registry_rejects_stale_snapshots_and_unknown_elements() {
        let mut reg = SnapshotRegistry::default();
        reg.replace(snap("s1", vec![el("btn", "button", "OK")]))
            .expect("replace");
        assert_eq!(reg.resolve("s1", "btn").expect("resolve").name, "OK");
        reg.replace(snap("s2", vec![el("btn", "button", "OK")]))
            .expect("replace");
        assert!(matches!(
            reg.resolve("s1", "btn"),
            Err(UiStateError::StaleSnapshot { .. })
        ));
        assert!(matches!(
            reg.resolve("s2", "nope"),
            Err(UiStateError::UnknownElement(_))
        ));
    }
}
