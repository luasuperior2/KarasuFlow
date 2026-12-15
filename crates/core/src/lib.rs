//! # karasuflow-core
//!
//! Platform-independent domain logic for KarasuFlow. Nothing in this crate
//! touches the operating system's windows, screen or network: platform
//! adapters (for example the future Windows adapter) implement the traits in
//! [`platform`] and the core decides what is allowed and what to do.
//!
//! Module map (see `sdd/REQUIREMENTS.md` for the IDs):
//!
//! | Module | Requirements |
//! |---|---|
//! | [`geometry`] | KF-005 normalized bounds, clamping, display choice |
//! | [`workspace`] | KF-005 / KF-006 profile data and restore planning |
//! | [`store`] | KF-006 / KF-009 local profile persistence, atomic writes, recovery |
//! | [`pet`] | KF-003 declarative pet manifest validation |
//! | [`policy`] | KF-007 / KF-008 typed actions, default-deny grants, routines |
//! | [`ui_state`] | KF-014 bounded UI snapshots with opaque, snapshot-scoped IDs |
//! | [`platform`] | KF-004 contract for window discovery adapters |
//!
//! Everything that comes from outside the core (files, UI text, AI output) is
//! treated as untrusted data and validated before use.

pub mod geometry;
pub mod pet;
pub mod platform;
pub mod policy;
pub mod store;
pub mod ui_state;
pub mod workspace;

/// Returns `true` when `s` contains no control characters (newlines, tabs, NUL...).
pub(crate) fn is_printable(s: &str) -> bool {
    !s.chars().any(char::is_control)
}
