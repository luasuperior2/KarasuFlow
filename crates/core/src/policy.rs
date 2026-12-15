//! Typed actions, default-deny permissions and local routines (KF-007, KF-008).
//!
//! Every action — whether the user built it in a routine editor or an AI
//! proposed it later (KF-015) — goes through [`evaluate`]. Anything not
//! explicitly granted is denied. There is deliberately no "run shell command"
//! action.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::geometry::Rect;
use crate::platform::WindowId;

/// Maximum steps in one routine.
pub const MAX_ROUTINE_STEPS: usize = 64;

/// Something KarasuFlow can do on the user's behalf.
///
/// JSON form uses a `type` tag, e.g. `{"type": "open_app", "app_id": "code.exe"}`.
/// Unknown types or fields are rejected when parsing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    /// Launch an application the user allowlisted.
    OpenApp { app_id: String },
    /// Restore a saved workspace profile.
    ApplyProfile { profile: String },
    /// Move one window that exists right now.
    MoveWindow { window: WindowId, bounds: Rect },
}

impl Action {
    /// The capability this action needs.
    pub fn capability(&self) -> Capability {
        match self {
            Action::OpenApp { .. } => Capability::OpenApps,
            Action::ApplyProfile { .. } | Action::MoveWindow { .. } => Capability::ArrangeWindows,
        }
    }
}

/// A permission the user can grant and revoke.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    OpenApps,
    ArrangeWindows,
}

/// What the user has allowed. Empty by default: nothing is allowed.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grants {
    #[serde(default)]
    pub capabilities: BTreeSet<Capability>,
    /// Applications `open_app` may launch (compared case-insensitively).
    #[serde(default)]
    pub allowed_apps: BTreeSet<String>,
}

impl Grants {
    pub fn grant(&mut self, capability: Capability) {
        self.capabilities.insert(capability);
    }

    pub fn revoke(&mut self, capability: Capability) {
        self.capabilities.remove(&capability);
    }
}

/// Facts about the current moment that actions are checked against.
#[derive(Debug, Clone, Default)]
pub struct Context {
    /// Window IDs that exist right now. Anything else is stale.
    pub live_windows: BTreeSet<WindowId>,
    /// Profile names that exist in the store.
    pub profiles: BTreeSet<String>,
}

/// Why an action was refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, thiserror::Error)]
#[serde(tag = "reason", rename_all = "snake_case")]
pub enum Denial {
    #[error("capability {0:?} has not been granted")]
    MissingCapability(Capability),
    #[error("application {0:?} is not on the allowlist")]
    AppNotAllowed(String),
    #[error("window {0:?} does not exist anymore (stale ID)")]
    StaleWindow(WindowId),
    #[error("profile {0:?} does not exist")]
    UnknownProfile(String),
    #[error("target bounds are empty")]
    EmptyBounds,
}

/// Decides whether `action` may run. Default deny.
pub fn evaluate(action: &Action, grants: &Grants, ctx: &Context) -> Result<(), Denial> {
    let needed = action.capability();
    if !grants.capabilities.contains(&needed) {
        return Err(Denial::MissingCapability(needed));
    }
    match action {
        Action::OpenApp { app_id } => {
            let allowed = grants
                .allowed_apps
                .iter()
                .any(|a| a.eq_ignore_ascii_case(app_id));
            if allowed {
                Ok(())
            } else {
                Err(Denial::AppNotAllowed(app_id.clone()))
            }
        }
        Action::ApplyProfile { profile } => {
            if ctx.profiles.contains(profile) {
                Ok(())
            } else {
                Err(Denial::UnknownProfile(profile.clone()))
            }
        }
        Action::MoveWindow { window, bounds } => {
            if !ctx.live_windows.contains(window) {
                Err(Denial::StaleWindow(window.clone()))
            } else if bounds.is_empty() {
                Err(Denial::EmptyBounds)
            } else {
                Ok(())
            }
        }
    }
}

/// A named list of actions the user built.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Routine {
    pub name: String,
    pub steps: Vec<Action>,
}

/// Routine parsing/validation errors.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum RoutineError {
    #[error("routine is not valid JSON or uses an unknown action: {0}")]
    Parse(String),
    #[error("routine must have 1-{MAX_ROUTINE_STEPS} steps")]
    BadLength,
}

impl Routine {
    pub fn from_json(json: &str) -> Result<Self, RoutineError> {
        let r: Routine =
            serde_json::from_str(json).map_err(|e| RoutineError::Parse(e.to_string()))?;
        if r.steps.is_empty() || r.steps.len() > MAX_ROUTINE_STEPS {
            return Err(RoutineError::BadLength);
        }
        Ok(r)
    }

    /// Dry run: what each step would do, without doing it.
    pub fn preview(&self, grants: &Grants, ctx: &Context) -> Vec<Result<(), Denial>> {
        self.steps
            .iter()
            .map(|a| evaluate(a, grants, ctx))
            .collect()
    }
}

/// Shared stop button. Cloning shares the same flag.
#[derive(Debug, Clone, Default)]
pub struct CancelToken(Arc<AtomicBool>);

impl CancelToken {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// Performs approved actions. Implemented by the platform layer.
pub trait ActionExecutor {
    fn execute(&mut self, action: &Action) -> Result<(), String>;
}

/// What happened to one step.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum StepOutcome {
    Done,
    Denied { denial: Denial },
    Failed { error: String },
    Cancelled,
}

/// Runs a routine step by step. Every step is re-checked against `grants` and
/// `ctx` right before it runs, so pass a fresh `Context` (not the one used for
/// the preview). `ctx` is not refreshed between steps. A denial or failure
/// stops the routine; the remaining steps are reported as cancelled.
pub fn run_routine(
    routine: &Routine,
    grants: &Grants,
    ctx: &Context,
    executor: &mut dyn ActionExecutor,
    cancel: &CancelToken,
) -> Vec<StepOutcome> {
    let mut outcomes = Vec::with_capacity(routine.steps.len());
    let mut stopped = false;
    for action in &routine.steps {
        if stopped || cancel.is_cancelled() {
            outcomes.push(StepOutcome::Cancelled);
            continue;
        }
        let outcome = match evaluate(action, grants, ctx) {
            Err(denial) => StepOutcome::Denied { denial },
            Ok(()) => match executor.execute(action) {
                Ok(()) => StepOutcome::Done,
                Err(error) => StepOutcome::Failed { error },
            },
        };
        stopped = outcome != StepOutcome::Done;
        outcomes.push(outcome);
    }
    outcomes
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Recorder {
        ran: Vec<Action>,
        fail_on: Option<usize>,
        cancel_after: Option<(usize, CancelToken)>,
    }

    impl ActionExecutor for Recorder {
        fn execute(&mut self, action: &Action) -> Result<(), String> {
            self.ran.push(action.clone());
            if let Some((n, token)) = &self.cancel_after {
                if self.ran.len() == *n {
                    token.cancel();
                }
            }
            if self.fail_on == Some(self.ran.len()) {
                return Err("app failed to start".into());
            }
            Ok(())
        }
    }

    fn recorder() -> Recorder {
        Recorder {
            ran: vec![],
            fail_on: None,
            cancel_after: None,
        }
    }

    fn full_grants() -> Grants {
        let mut g = Grants::default();
        g.grant(Capability::OpenApps);
        g.grant(Capability::ArrangeWindows);
        g.allowed_apps.insert("code.exe".into());
        g
    }

    fn open(app: &str) -> Action {
        Action::OpenApp { app_id: app.into() }
    }

    #[test]
    fn default_grants_deny_everything() {
        let ctx = Context::default();
        assert_eq!(
            evaluate(&open("code.exe"), &Grants::default(), &ctx),
            Err(Denial::MissingCapability(Capability::OpenApps))
        );
    }

    #[test]
    fn allowlist_is_case_insensitive_and_strict() {
        let ctx = Context::default();
        assert_eq!(evaluate(&open("CODE.EXE"), &full_grants(), &ctx), Ok(()));
        assert!(matches!(
            evaluate(&open("cmd.exe"), &full_grants(), &ctx),
            Err(Denial::AppNotAllowed(_))
        ));
    }

    #[test]
    fn revoking_a_capability_takes_effect_immediately() {
        let mut g = full_grants();
        g.revoke(Capability::OpenApps);
        assert!(evaluate(&open("code.exe"), &g, &Context::default()).is_err());
    }

    #[test]
    fn stale_window_ids_are_denied() {
        let mut ctx = Context::default();
        ctx.live_windows.insert(WindowId::from("w1"));
        let mv = |id: &str| Action::MoveWindow {
            window: id.into(),
            bounds: Rect::new(0, 0, 100, 100),
        };
        assert_eq!(evaluate(&mv("w1"), &full_grants(), &ctx), Ok(()));
        assert!(matches!(
            evaluate(&mv("w2"), &full_grants(), &ctx),
            Err(Denial::StaleWindow(_))
        ));
    }

    #[test]
    fn unknown_action_types_and_fields_do_not_parse() {
        let shell = r#"{"name": "x", "steps": [{"type": "run_shell", "cmd": "del *"}]}"#;
        assert!(matches!(
            Routine::from_json(shell),
            Err(RoutineError::Parse(_))
        ));
        let extra =
            r#"{"name": "x", "steps": [{"type": "open_app", "app_id": "a", "args": "-x"}]}"#;
        assert!(matches!(
            Routine::from_json(extra),
            Err(RoutineError::Parse(_))
        ));
        let empty = r#"{"name": "x", "steps": []}"#;
        assert_eq!(Routine::from_json(empty), Err(RoutineError::BadLength));
    }

    #[test]
    fn preview_does_not_execute_anything() {
        let routine = Routine {
            name: "Morning".into(),
            steps: vec![open("code.exe"), open("cmd.exe")],
        };
        let preview = routine.preview(&full_grants(), &Context::default());
        assert!(preview[0].is_ok());
        assert!(preview[1].is_err());
    }

    #[test]
    fn run_stops_at_first_denial() {
        let routine = Routine {
            name: "r".into(),
            steps: vec![open("code.exe"), open("cmd.exe"), open("code.exe")],
        };
        let mut exec = recorder();
        let out = run_routine(
            &routine,
            &full_grants(),
            &Context::default(),
            &mut exec,
            &CancelToken::default(),
        );
        assert_eq!(out[0], StepOutcome::Done);
        assert!(matches!(out[1], StepOutcome::Denied { .. }));
        assert_eq!(out[2], StepOutcome::Cancelled);
        assert_eq!(exec.ran.len(), 1);
    }

    #[test]
    fn run_reports_failures_and_honours_cancel() {
        let routine = Routine {
            name: "r".into(),
            steps: vec![open("code.exe"), open("code.exe"), open("code.exe")],
        };
        let token = CancelToken::default();
        let mut exec = recorder();
        exec.cancel_after = Some((1, token.clone()));
        let out = run_routine(
            &routine,
            &full_grants(),
            &Context::default(),
            &mut exec,
            &token,
        );
        assert_eq!(
            out,
            vec![
                StepOutcome::Done,
                StepOutcome::Cancelled,
                StepOutcome::Cancelled
            ]
        );

        let mut failing = recorder();
        failing.fail_on = Some(1);
        let out = run_routine(
            &routine,
            &full_grants(),
            &Context::default(),
            &mut failing,
            &CancelToken::default(),
        );
        assert!(matches!(out[0], StepOutcome::Failed { .. }));
        assert_eq!(out[1], StepOutcome::Cancelled);
    }
}
