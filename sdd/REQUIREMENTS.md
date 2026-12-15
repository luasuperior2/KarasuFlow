# Requirements

Requirements start as **Proposed**; the status table below tracks progress. Windows 11 is the initial verification target; Windows 10 compatibility is optional and requires explicit testing. No admin privileges required for normal use.

| ID | Requirement | Acceptance criteria |
|---|---|---|
| KF-001 | Bootstrap desktop shell | Launches on a clean supported Windows machine, shows settings/tray and exits without orphan processes. |
| KF-002 | Optional pet overlay | Transparent movable window; at least idle and move states; disable/hide immediately; does not steal keyboard focus while idle. |
| KF-003 | Pet manifest | Load a locally licensed declarative pack; reject missing assets, invalid paths and unsupported versions. |
| KF-004 | Window discovery | List eligible visible top-level windows; no elevated/protected UI bypass; exclude own overlay. |
| KF-005 | Workspace save/restore | Save selected windows and normalized bounds; restore on same or changed display geometry, clamp to visible screen, report unmatched windows. |
| KF-006 | Profiles | Create, rename, switch and delete profiles with confirmation; persist across restart; basic operation offline. |
| KF-007 | Local routine | Allowlisted open-app and layout actions; preview, cancel and report failures; no arbitrary shell execution. |
| KF-008 | Permissions | Explicit capability grants, default deny for unrecognized actions, no hidden execution; revoke and stop. |
| KF-009 | Persistence | Versioned local settings; atomic saves, corrupt-file recovery and no secrets in plain text config. |
| KF-010 | Packaging | Windows installer or portable artifact produced on documented cloud runner; installation and removal smoke-tested. |
| KF-011 | Accessibility | Keyboard-operable settings, readable contrast, reduced-motion toggle and labels for controls. |
| KF-012 | Performance | Proposed idle targets on documented reference hardware: CPU median <= 2%, total app process working set <= 200 MiB with pet active, excluding external models. Measure and report; adjust only via ADR. |
| KF-013 | AI provider adapters (later) | User opts in and selects provider; keys stored in OS vault; usage/cost notice; offline core unchanged. |
| KF-014 | Structured UI state (later) | Scoped UI Automation snapshot with opaque IDs, redaction and size bounds; stale IDs rejected; screenshots opt-in. |
| KF-015 | AI actions (later) | Structured proposals validated in core, scoped permissions, explicit confirmation for sensitive actions, stop button and local redacted audit. |
| KF-016 | Plugins (later) | Versioned manifest with declared capabilities, reject incompatible extensions and default-deny unauthorized actions. |

## Non-goals for MVP
Voice assistants, arbitrary control of the PC, unattended agents, marketplace, paid hosting, cross-platform parity, arbitrary code execution, online sync and commercial distribution are not MVP requirements.

## Status (updated with each change)
"In progress" means the platform-independent logic exists in `crates/core` with unit tests; it does **not** mean a user can use the feature yet. Nothing is Verified until the Windows checks in [VERIFICATION.md](VERIFICATION.md) pass with evidence.

| ID | Status | What exists | What is missing |
|---|---|---|---|
| KF-001 | Proposed | — | Tauri shell (B01) |
| KF-002 | Proposed | — | Overlay window and renderer |
| KF-003 | In progress | `core::pet` manifest parsing, path-traversal and asset checks; example pack; `karasu pet` | Loading into a renderer |
| KF-004 | In progress | `platform::WindowProvider` contract and mock | Windows adapter (B05) |
| KF-005 | In progress | `geometry` normalize/clamp, `workspace::plan_restore` and `apply_plan` with unmatched/denied reporting | Real adapter, mixed-DPI tests (B11) |
| KF-006 | In progress | `store::ProfileStore` create, load, list, rename, delete | UI with delete confirmation |
| KF-007 | In progress | `policy::Routine` preview, `run_routine` with cancel and per-step outcomes | Executor on Windows, routine editor (B14) |
| KF-008 | In progress | `policy::Grants` default deny, revoke, allowlist, stale-ID denial | Grants UI and persistence |
| KF-009 | In progress | Versioned profiles, atomic writes, corrupt-file quarantine | Settings file, migrations when v2 exists |
| KF-010 | Proposed | — | Packaging (B02) |
| KF-011 | Proposed | — | UI |
| KF-012 | Proposed | — | Measurement once the app runs |
| KF-013 | Proposed | — | Approved AI contract |
| KF-014 | In progress | `core::ui_state` bounded snapshot, redaction, snapshot-scoped IDs | UI Automation adapter (B17) |
| KF-015 | Proposed | Policy checks it would reuse | AI contract and confirmation UI |
| KF-016 | Proposed | — | Plugin specification (B19) |
