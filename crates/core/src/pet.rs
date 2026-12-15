//! Declarative pet packs (KF-003).
//!
//! A pet pack is a folder with a `manifest.json` and image frames. Packs are
//! data only: no scripts, no network, no paths outside the pack folder.
//!
//! ```json
//! {
//!   "schema_version": 1,
//!   "id": "karasu-crow",
//!   "name": "Karasu",
//!   "author": "KarasuFlow contributors",
//!   "license": "MIT",
//!   "frame_size": { "width": 32, "height": 32 },
//!   "states": {
//!     "idle": { "frames": ["idle/0.png", "idle/1.png"], "fps": 4 },
//!     "move": { "frames": ["move/0.png"], "fps": 8 }
//!   }
//! }
//! ```

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Pack format this build understands.
pub const PET_SCHEMA_VERSION: u32 = 1;
/// States every pack must provide.
pub const REQUIRED_STATES: [&str; 2] = ["idle", "move"];
/// Image formats accepted for frames.
pub const ALLOWED_EXTENSIONS: [&str; 2] = ["png", "webp"];
pub const MAX_FRAMES_PER_STATE: usize = 120;
pub const MAX_STATES: usize = 32;
pub const MAX_FRAME_SIDE: u32 = 512;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PetManifest {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub author: String,
    /// SPDX identifier or short license name for the artwork.
    pub license: String,
    pub frame_size: FrameSize,
    pub states: BTreeMap<String, AnimationState>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrameSize {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnimationState {
    pub frames: Vec<String>,
    pub fps: u32,
    #[serde(default = "default_true", rename = "loop")]
    pub looping: bool,
}

fn default_true() -> bool {
    true
}

/// Every reason a pack can be rejected. Validation collects all of them so
/// pack authors can fix everything in one pass.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PetIssue {
    #[error("manifest is not valid JSON or has unexpected fields: {0}")]
    Parse(String),
    #[error("unsupported schema_version {0} (supported: {PET_SCHEMA_VERSION})")]
    UnsupportedVersion(u32),
    #[error("id must be 1-64 lowercase letters, digits or '-'")]
    InvalidId,
    #[error("{0} must be 1-128 printable characters")]
    InvalidText(&'static str),
    #[error("frame_size must be between 1 and {MAX_FRAME_SIDE} pixels per side")]
    InvalidFrameSize,
    #[error("required state {0:?} is missing")]
    MissingState(&'static str),
    #[error("too many states ({0}, limit {MAX_STATES})")]
    TooManyStates(usize),
    #[error("state name {0:?} must be 1-32 lowercase letters, digits or '_'")]
    InvalidStateName(String),
    #[error("state {state:?}: {reason}")]
    InvalidState { state: String, reason: String },
    #[error("state {state:?}: frame path {path:?} is not allowed ({reason})")]
    UnsafePath {
        state: String,
        path: String,
        reason: &'static str,
    },
    #[error("state {state:?}: frame {path:?} does not exist in the pack")]
    MissingAsset { state: String, path: String },
}

/// Parses a manifest without touching the file system.
pub fn parse_manifest(json: &str) -> Result<PetManifest, PetIssue> {
    serde_json::from_str(json).map_err(|e| PetIssue::Parse(e.to_string()))
}

/// Checks a frame path: relative, forward slashes, no `..`, allowed extension.
pub fn check_frame_path(path: &str) -> Result<(), &'static str> {
    if path.is_empty() || path.len() > 255 {
        return Err("must be 1-255 bytes");
    }
    if !crate::is_printable(path) {
        return Err("contains control characters");
    }
    if path.contains('\\') {
        return Err("use '/' as separator");
    }
    if path.starts_with('/') || path.contains(':') {
        return Err("must be relative to the pack folder");
    }
    for part in path.split('/') {
        if part.is_empty() || part == "." || part == ".." {
            return Err("must not contain empty, '.' or '..' segments");
        }
    }
    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase);
    match ext {
        Some(e) if ALLOWED_EXTENSIONS.contains(&e.as_str()) => Ok(()),
        _ => Err("extension must be .png or .webp"),
    }
}

impl PetManifest {
    /// Validates the manifest. `asset_exists` is asked about every frame path
    /// that passed the safety checks; pass `|_| true` to skip file checks.
    pub fn validate(&self, asset_exists: impl Fn(&str) -> bool) -> Vec<PetIssue> {
        let mut issues = Vec::new();
        if self.schema_version != PET_SCHEMA_VERSION {
            issues.push(PetIssue::UnsupportedVersion(self.schema_version));
            return issues;
        }
        let id_ok = !self.id.is_empty()
            && self.id.len() <= 64
            && self
                .id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !id_ok {
            issues.push(PetIssue::InvalidId);
        }
        for (field, value) in [
            ("name", &self.name),
            ("author", &self.author),
            ("license", &self.license),
        ] {
            let len = value.trim().chars().count();
            if len == 0 || len > 128 || !crate::is_printable(value) {
                issues.push(PetIssue::InvalidText(field));
            }
        }
        let FrameSize { width, height } = self.frame_size;
        if !(1..=MAX_FRAME_SIDE).contains(&width) || !(1..=MAX_FRAME_SIDE).contains(&height) {
            issues.push(PetIssue::InvalidFrameSize);
        }
        for required in REQUIRED_STATES {
            if !self.states.contains_key(required) {
                issues.push(PetIssue::MissingState(required));
            }
        }
        if self.states.len() > MAX_STATES {
            issues.push(PetIssue::TooManyStates(self.states.len()));
        }
        for (name, state) in &self.states {
            let name_ok = !name.is_empty()
                && name.len() <= 32
                && name
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
            if !name_ok {
                issues.push(PetIssue::InvalidStateName(name.clone()));
            }
            let bad = |reason: String| PetIssue::InvalidState {
                state: name.clone(),
                reason,
            };
            if state.frames.is_empty() {
                issues.push(bad("needs at least one frame".into()));
            }
            if state.frames.len() > MAX_FRAMES_PER_STATE {
                issues.push(bad(format!("more than {MAX_FRAMES_PER_STATE} frames")));
            }
            if !(1..=60).contains(&state.fps) {
                issues.push(bad("fps must be between 1 and 60".into()));
            }
            for frame in &state.frames {
                match check_frame_path(frame) {
                    Err(reason) => issues.push(PetIssue::UnsafePath {
                        state: name.clone(),
                        path: frame.clone(),
                        reason,
                    }),
                    Ok(()) if !asset_exists(frame) => issues.push(PetIssue::MissingAsset {
                        state: name.clone(),
                        path: frame.clone(),
                    }),
                    Ok(()) => {}
                }
            }
        }
        issues
    }
}

/// Resolves a checked frame path inside `pack_dir`, refusing anything that
/// would land outside it (including through symbolic links).
pub fn resolve_in_pack(pack_dir: &Path, frame: &str) -> Option<PathBuf> {
    check_frame_path(frame).ok()?;
    let root = pack_dir.canonicalize().ok()?;
    let mut candidate = root.clone();
    for part in Path::new(frame).components() {
        match part {
            Component::Normal(p) => candidate.push(p),
            _ => return None,
        }
    }
    let real = candidate.canonicalize().ok()?;
    (real.starts_with(&root) && real.is_file()).then_some(real)
}

/// Loads `manifest.json` from a pack folder and validates it, including that
/// every frame exists inside the folder.
pub fn validate_pack_dir(pack_dir: &Path) -> Result<PetManifest, Vec<PetIssue>> {
    let manifest_path = pack_dir.join("manifest.json");
    let text = crate::read_text_limited(&manifest_path, crate::MAX_JSON_BYTES)
        .map_err(|e| vec![PetIssue::Parse(format!("{}: {e}", manifest_path.display()))])?;
    let manifest = parse_manifest(&text).map_err(|e| vec![e])?;
    let issues = manifest.validate(|frame| resolve_in_pack(pack_dir, frame).is_some());
    if issues.is_empty() {
        Ok(manifest)
    } else {
        Err(issues)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = r#"{
        "schema_version": 1,
        "id": "test-crow",
        "name": "Test crow",
        "author": "Tests",
        "license": "MIT",
        "frame_size": { "width": 32, "height": 32 },
        "states": {
            "idle": { "frames": ["idle/0.png", "idle/1.png"], "fps": 4 },
            "move": { "frames": ["move/0.webp"], "fps": 8, "loop": false }
        }
    }"#;

    #[test]
    fn accepts_a_good_manifest() {
        let m = parse_manifest(GOOD).expect("parse");
        assert_eq!(m.validate(|_| true), vec![]);
        assert!(!m.states["move"].looping);
        assert!(m.states["idle"].looping);
    }

    #[test]
    fn rejects_path_traversal_and_absolute_paths() {
        for bad in [
            "../secret.png",
            "idle/../../x.png",
            "/etc/x.png",
            "C:/x.png",
            "idle\\0.png",
            "idle//0.png",
            "./idle.png",
            "idle/0.exe",
            "idle/0",
        ] {
            assert!(check_frame_path(bad).is_err(), "{bad} should be rejected");
        }
        assert!(check_frame_path("idle/0.PNG").is_ok());
    }

    #[test]
    fn reports_missing_states_assets_and_bad_fields_together() {
        let json = r#"{
            "schema_version": 1, "id": "Bad Id", "name": "", "author": "a", "license": "MIT",
            "frame_size": { "width": 0, "height": 32 },
            "states": { "idle": { "frames": ["idle/0.png", "../x.png"], "fps": 0 } }
        }"#;
        let issues = parse_manifest(json).expect("parse").validate(|_| false);
        assert!(issues.contains(&PetIssue::InvalidId));
        assert!(issues.contains(&PetIssue::InvalidText("name")));
        assert!(issues.contains(&PetIssue::InvalidFrameSize));
        assert!(issues.contains(&PetIssue::MissingState("move")));
        assert!(issues
            .iter()
            .any(|i| matches!(i, PetIssue::UnsafePath { .. })));
        assert!(issues
            .iter()
            .any(|i| matches!(i, PetIssue::MissingAsset { .. })));
        assert!(issues
            .iter()
            .any(|i| matches!(i, PetIssue::InvalidState { .. })));
    }

    #[test]
    fn rejects_unsupported_versions_and_unknown_fields() {
        let future = GOOD.replace("\"schema_version\": 1", "\"schema_version\": 2");
        let m = parse_manifest(&future).expect("parse");
        assert_eq!(m.validate(|_| true), vec![PetIssue::UnsupportedVersion(2)]);

        let script = GOOD.replace(
            "\"license\": \"MIT\",",
            "\"license\": \"MIT\", \"script\": \"evil.js\",",
        );
        assert!(matches!(parse_manifest(&script), Err(PetIssue::Parse(_))));
    }

    #[test]
    fn example_pack_in_repository_is_valid() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/pets/karasu-crow");
        let manifest = validate_pack_dir(&dir).expect("example pack must stay valid");
        assert_eq!(manifest.id, "karasu-crow");
    }
}
