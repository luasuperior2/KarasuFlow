//! Workspace profiles: saved window layouts and how to restore them (KF-005, KF-006).

use serde::{Deserialize, Serialize};

use crate::geometry::{self, Display, NormalizedRect, Rect};
use crate::platform::{LiveWindow, PlatformError, WindowId, WindowProvider, WindowState};

/// Current profile file format. Bump only with a migration and an ADR.
pub const PROFILE_SCHEMA_VERSION: u32 = 1;
/// Upper bound on windows per profile, to keep files and restore time bounded.
pub const MAX_WINDOWS_PER_PROFILE: usize = 256;
/// Upper bound on a profile name, in characters.
pub const MAX_PROFILE_NAME_CHARS: usize = 64;

/// A saved layout.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub schema_version: u32,
    pub name: String,
    #[serde(default)]
    pub windows: Vec<SavedWindow>,
}

/// One window inside a profile.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedWindow {
    /// Application identifier, matched case-insensitively (for example `code.exe`).
    pub app_id: String,
    /// Optional text the live title should contain, to tell two windows of one app apart.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_hint: Option<String>,
    pub placement: NormalizedRect,
    #[serde(default)]
    pub state: WindowState,
}

/// Problems found in a profile.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum ProfileError {
    #[error("profile is not valid JSON or has unexpected fields: {0}")]
    Parse(String),
    #[error("unsupported profile schema version {found} (this build supports {supported})")]
    UnsupportedVersion { found: u32, supported: u32 },
    #[error("profile name must be 1-{MAX_PROFILE_NAME_CHARS} printable characters")]
    InvalidName,
    #[error("profile has {0} windows; the limit is {MAX_WINDOWS_PER_PROFILE}")]
    TooManyWindows(usize),
    #[error("window #{index} is invalid: {reason}")]
    InvalidWindow { index: usize, reason: &'static str },
}

impl Profile {
    /// Creates an empty profile with a validated name.
    pub fn new(name: impl Into<String>) -> Result<Self, ProfileError> {
        let profile = Self {
            schema_version: PROFILE_SCHEMA_VERSION,
            name: name.into(),
            windows: Vec::new(),
        };
        profile.validate()?;
        Ok(profile)
    }

    /// Captures the current layout of `windows`.
    ///
    /// Bounds are clamped to the chosen display's work area first, so a window
    /// that hangs far off-screen (or an adapter that reports Windows' minimized
    /// position of -32000) is saved as a visible window instead of making the
    /// whole capture fail. Adapters should report the restored ("normal")
    /// bounds of minimized and maximized windows; see [`LiveWindow::bounds`].
    pub fn capture(
        name: impl Into<String>,
        windows: &[LiveWindow],
        displays: &[Display],
    ) -> Result<Self, ProfileError> {
        let mut profile = Self::new(name)?;
        for w in windows {
            let Some(display) = geometry::display_for(&w.bounds, displays) else {
                continue;
            };
            profile.windows.push(SavedWindow {
                app_id: w.app_id.clone(),
                title_hint: None,
                placement: geometry::normalize(
                    &geometry::clamp_to(&w.bounds, &display.work_area),
                    display,
                ),
                state: w.state,
            });
        }
        profile.validate()?;
        Ok(profile)
    }

    /// Parses and validates a profile from JSON.
    pub fn from_json(json: &str) -> Result<Self, ProfileError> {
        let profile: Profile =
            serde_json::from_str(json).map_err(|e| ProfileError::Parse(e.to_string()))?;
        profile.validate()?;
        Ok(profile)
    }

    /// Serializes to pretty JSON.
    pub fn to_json(&self) -> String {
        // Serializing plain structs of strings and numbers cannot fail; NaN is
        // rejected by `validate` before profiles are saved.
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// Checks version, name, size limits and every window.
    pub fn validate(&self) -> Result<(), ProfileError> {
        if self.schema_version != PROFILE_SCHEMA_VERSION {
            return Err(ProfileError::UnsupportedVersion {
                found: self.schema_version,
                supported: PROFILE_SCHEMA_VERSION,
            });
        }
        if !valid_name(&self.name) {
            return Err(ProfileError::InvalidName);
        }
        if self.windows.len() > MAX_WINDOWS_PER_PROFILE {
            return Err(ProfileError::TooManyWindows(self.windows.len()));
        }
        for (index, w) in self.windows.iter().enumerate() {
            let invalid = |reason| ProfileError::InvalidWindow { index, reason };
            if w.app_id.trim().is_empty() || w.app_id.len() > 260 || !crate::is_printable(&w.app_id)
            {
                return Err(invalid("app_id must be 1-260 printable characters"));
            }
            if let Some(hint) = &w.title_hint {
                if hint.chars().count() > 256 || !crate::is_printable(hint) {
                    return Err(invalid(
                        "title_hint must be at most 256 printable characters",
                    ));
                }
            }
            let display_id = &w.placement.display_id;
            if display_id.is_empty() || display_id.len() > 256 || !crate::is_printable(display_id) {
                return Err(invalid("display_id must be 1-256 printable characters"));
            }
            if !w.placement.is_valid() {
                return Err(invalid("placement has non-finite or out-of-range values"));
            }
        }
        Ok(())
    }
}

fn valid_name(name: &str) -> bool {
    let trimmed = name.trim();
    !trimmed.is_empty()
        && trimmed == name
        && name.chars().count() <= MAX_PROFILE_NAME_CHARS
        && crate::is_printable(name)
}

/// One move the platform adapter should perform.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RestoreStep {
    pub window: WindowId,
    pub bounds: Rect,
    pub state: WindowState,
    /// `true` when the saved display was missing and the window went to the primary display.
    pub moved_to_fallback_display: bool,
}

/// What restoring a profile would do. Build it, show it (dry run), then apply it.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct RestorePlan {
    pub steps: Vec<RestoreStep>,
    /// Indexes into `profile.windows` that had no matching open window.
    pub unmatched: Vec<usize>,
}

/// Restore planning errors.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RestoreError {
    #[error("no displays were reported, so nothing can be placed")]
    NoDisplays,
}

/// Matches saved windows to open ones and computes clamped target bounds.
///
/// Matching: same `app_id` (case-insensitive); when a `title_hint` is set, a
/// window whose title contains it is preferred. Each open window is used once.
pub fn plan_restore(
    profile: &Profile,
    live: &[LiveWindow],
    displays: &[Display],
) -> Result<RestorePlan, RestoreError> {
    let primary = geometry::primary_display(displays).ok_or(RestoreError::NoDisplays)?;
    let mut used = vec![false; live.len()];
    let mut plan = RestorePlan::default();

    for (index, saved) in profile.windows.iter().enumerate() {
        let Some(found) = find_match(saved, live, &used) else {
            plan.unmatched.push(index);
            continue;
        };
        used[found] = true;

        let (display, fallback) = match displays.iter().find(|d| d.id == saved.placement.display_id)
        {
            Some(d) => (d, false),
            None => (primary, true),
        };
        let raw = geometry::denormalize(&saved.placement, display);
        plan.steps.push(RestoreStep {
            window: live[found].id.clone(),
            bounds: geometry::clamp_to(&raw, &display.work_area),
            state: saved.state,
            moved_to_fallback_display: fallback,
        });
    }
    Ok(plan)
}

fn find_match(saved: &SavedWindow, live: &[LiveWindow], used: &[bool]) -> Option<usize> {
    let candidates = live
        .iter()
        .enumerate()
        .filter(|(i, w)| !used[*i] && w.app_id.eq_ignore_ascii_case(&saved.app_id));
    let mut first = None;
    for (i, w) in candidates {
        match &saved.title_hint {
            Some(hint) if w.title.to_lowercase().contains(&hint.to_lowercase()) => return Some(i),
            _ => {
                first.get_or_insert(i);
            }
        }
    }
    first
}

/// Result of applying a plan.
#[derive(Debug, Default, PartialEq)]
pub struct ApplyReport {
    pub applied: Vec<WindowId>,
    pub failed: Vec<(WindowId, PlatformError)>,
}

/// Applies a plan through an adapter. One failing window does not stop the others.
pub fn apply_plan(plan: &RestorePlan, provider: &mut dyn WindowProvider) -> ApplyReport {
    let mut report = ApplyReport::default();
    for step in &plan.steps {
        match provider.set_bounds(&step.window, step.bounds, step.state) {
            Ok(()) => report.applied.push(step.window.clone()),
            Err(e) => report.failed.push((step.window.clone(), e)),
        }
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::MockWindowProvider;

    fn display(id: &str, x: i32, w: u32, primary: bool) -> Display {
        Display {
            id: id.into(),
            work_area: Rect::new(x, 0, w, 1000),
            primary,
        }
    }

    fn live(id: &str, app: &str, title: &str, bounds: Rect) -> LiveWindow {
        LiveWindow {
            id: id.into(),
            app_id: app.into(),
            title: title.into(),
            bounds,
            state: WindowState::Normal,
        }
    }

    #[test]
    fn capture_then_restore_on_same_setup_is_identity() {
        let displays = vec![display("main", 0, 2000, true)];
        let windows = vec![
            live("1", "code.exe", "proj", Rect::new(0, 0, 1000, 1000)),
            live("2", "firefox.exe", "docs", Rect::new(1000, 0, 1000, 1000)),
        ];
        let profile = Profile::capture("Work", &windows, &displays).expect("valid profile");
        let plan = plan_restore(&profile, &windows, &displays).expect("plan");
        assert!(plan.unmatched.is_empty());
        assert_eq!(plan.steps[0].bounds, windows[0].bounds);
        assert_eq!(plan.steps[1].bounds, windows[1].bounds);
    }

    #[test]
    fn missing_display_falls_back_to_primary_and_is_clamped() {
        let before = vec![
            display("main", 0, 2000, true),
            display("right", 2000, 2000, false),
        ];
        let windows = vec![live("1", "code.exe", "", Rect::new(2500, 0, 1500, 1000))];
        let profile = Profile::capture("Dual", &windows, &before).expect("profile");

        let after = vec![display("main", 0, 1200, true)];
        let plan = plan_restore(&profile, &windows, &after).expect("plan");
        let step = &plan.steps[0];
        assert!(step.moved_to_fallback_display);
        assert!(step.bounds.right() <= 1200);
        assert!(step.bounds.x >= 0);
    }

    #[test]
    fn capture_keeps_far_offscreen_and_minimized_windows() {
        let displays = vec![display("main", 0, 2000, true)];
        let windows = vec![
            live("1", "code.exe", "", Rect::new(0, 0, 800, 600)),
            // Windows reports minimized windows at (-32000, -32000).
            live("2", "spotify.exe", "", Rect::new(-32000, -32000, 160, 28)),
            live("3", "game.exe", "", Rect::new(50_000, 0, 800, 600)),
        ];
        let profile = Profile::capture("Messy", &windows, &displays).expect("capture");
        assert_eq!(profile.windows.len(), 3);
        assert!(profile.windows.iter().all(|w| w.placement.is_valid()));
    }

    #[test]
    fn unmatched_windows_are_reported() {
        let displays = vec![display("main", 0, 2000, true)];
        let saved = vec![live("1", "game.exe", "", Rect::new(0, 0, 100, 100))];
        let profile = Profile::capture("Play", &saved, &displays).expect("profile");
        let plan = plan_restore(&profile, &[], &displays).expect("plan");
        assert_eq!(plan.unmatched, vec![0]);
        assert!(plan.steps.is_empty());
    }

    #[test]
    fn title_hint_picks_the_right_window_of_the_same_app() {
        let displays = vec![display("main", 0, 2000, true)];
        let mut profile = Profile::new("Hints").expect("profile");
        profile.windows.push(SavedWindow {
            app_id: "CODE.EXE".into(),
            title_hint: Some("karasu".into()),
            placement: geometry::normalize(&Rect::new(0, 0, 500, 500), &displays[0]),
            state: WindowState::Normal,
        });
        let open = vec![
            live(
                "a",
                "code.exe",
                "honbun - Visual Studio Code",
                Rect::new(0, 0, 10, 10),
            ),
            live(
                "b",
                "code.exe",
                "KarasuFlow - Visual Studio Code",
                Rect::new(0, 0, 10, 10),
            ),
        ];
        let plan = plan_restore(&profile, &open, &displays).expect("plan");
        assert_eq!(plan.steps[0].window, WindowId::from("b"));
    }

    #[test]
    fn each_open_window_is_used_once() {
        let displays = vec![display("main", 0, 2000, true)];
        let saved = vec![
            live("1", "code.exe", "", Rect::new(0, 0, 100, 100)),
            live("2", "code.exe", "", Rect::new(100, 0, 100, 100)),
        ];
        let profile = Profile::capture("Two", &saved, &displays).expect("profile");
        let only_one = vec![saved[0].clone()];
        let plan = plan_restore(&profile, &only_one, &displays).expect("plan");
        assert_eq!(plan.steps.len(), 1);
        assert_eq!(plan.unmatched, vec![1]);
    }

    #[test]
    fn no_displays_is_an_error() {
        let profile = Profile::new("Empty").expect("profile");
        assert_eq!(
            plan_restore(&profile, &[], &[]),
            Err(RestoreError::NoDisplays)
        );
    }

    #[test]
    fn apply_reports_denied_windows_and_continues() {
        let displays = vec![display("main", 0, 2000, true)];
        let windows = vec![
            live("1", "a.exe", "", Rect::new(0, 0, 100, 100)),
            live("2", "b.exe", "", Rect::new(0, 0, 100, 100)),
        ];
        let profile = Profile::capture("P", &windows, &displays).expect("profile");
        let plan = plan_restore(&profile, &windows, &displays).expect("plan");
        let mut provider = MockWindowProvider {
            displays,
            windows,
            denied: vec![WindowId::from("1")],
        };
        let report = apply_plan(&plan, &mut provider);
        assert_eq!(report.applied, vec![WindowId::from("2")]);
        assert!(matches!(report.failed[0].1, PlatformError::AccessDenied(_)));
    }

    #[test]
    fn json_round_trip_and_validation() {
        let displays = vec![display("main", 0, 2000, true)];
        let windows = vec![live("1", "code.exe", "", Rect::new(10, 20, 300, 400))];
        let profile = Profile::capture("Round trip", &windows, &displays).expect("profile");
        let parsed = Profile::from_json(&profile.to_json()).expect("parse");
        assert_eq!(parsed, profile);
    }

    #[test]
    fn rejects_bad_names_versions_and_unknown_fields() {
        assert_eq!(Profile::new(""), Err(ProfileError::InvalidName));
        assert_eq!(Profile::new(" padded "), Err(ProfileError::InvalidName));
        assert_eq!(Profile::new("line\nbreak"), Err(ProfileError::InvalidName));
        assert_eq!(Profile::new("x".repeat(65)), Err(ProfileError::InvalidName));

        let future = r#"{"schema_version": 99, "name": "x", "windows": []}"#;
        assert!(matches!(
            Profile::from_json(future),
            Err(ProfileError::UnsupportedVersion { found: 99, .. })
        ));
        let extra = r#"{"schema_version": 1, "name": "x", "windows": [], "token": "secret"}"#;
        assert!(matches!(
            Profile::from_json(extra),
            Err(ProfileError::Parse(_))
        ));
        let extra_in_placement = r#"{"schema_version": 1, "name": "x", "windows": [
            {"app_id": "a.exe", "placement": {"display_id": "D", "x": 0, "y": 0,
             "width": 1, "height": 1, "token": "secret"}}]}"#;
        assert!(matches!(
            Profile::from_json(extra_in_placement),
            Err(ProfileError::Parse(_))
        ));
        let long_display = format!(
            r#"{{"schema_version": 1, "name": "x", "windows": [
            {{"app_id": "a.exe", "placement": {{"display_id": "{}", "x": 0, "y": 0,
             "width": 1, "height": 1}}}}]}}"#,
            "d".repeat(300)
        );
        assert!(matches!(
            Profile::from_json(&long_display),
            Err(ProfileError::InvalidWindow { .. })
        ));
    }
}
