# Requirements

KF-001 is **In progress** with the initial desktop shell. All other runtime requirements remain **Proposed**; no acceptance criteria are complete until evidence is recorded. Windows 11 is the initial verification target; Windows 10 compatibility is optional and requires explicit testing. No admin privileges required for normal use.

| ID | Requirement | Status | Acceptance criteria |
|---|---|---|---|
| KF-001 | Bootstrap desktop shell | In progress | Launches on a clean supported Windows machine, shows settings/tray and exits without orphan processes. |
| KF-002 | Optional pet overlay | Proposed | Transparent movable window; at least idle and move states; disable/hide immediately; does not steal keyboard focus while idle. |
| KF-003 | Pet manifest | Proposed | Load a locally licensed declarative pack; reject missing assets, invalid paths and unsupported versions. |
| KF-004 | Window discovery | Proposed | List eligible visible top-level windows; no elevated/protected UI bypass; exclude own overlay. |
| KF-005 | Workspace save/restore | Proposed | Save selected windows and normalized bounds; restore on same or changed display geometry, clamp to visible screen, report unmatched windows. |
| KF-006 | Profiles | Proposed | Create, rename, switch and delete profiles with confirmation; persist across restart; basic operation offline. |
| KF-007 | Local routine | Proposed | Allowlisted open-app and layout actions; preview, cancel and report failures; no arbitrary shell execution. |
| KF-008 | Permissions | Proposed | Explicit capability grants, default deny for unrecognized actions, no hidden execution; revoke and stop. |
| KF-009 | Persistence | Proposed | Versioned local settings; atomic saves, corrupt-file recovery and no secrets in plain text config. |
| KF-010 | Packaging | Proposed | Windows installer or portable artifact produced on documented cloud runner; installation and removal smoke-tested. |
| KF-011 | Accessibility | Proposed | Keyboard-operable settings, readable contrast, reduced-motion toggle and labels for controls. |
| KF-012 | Performance | Proposed | Proposed idle targets on documented reference hardware: CPU median <= 2%, total app process working set <= 200 MiB with pet active, excluding external models. Measure and report; adjust only via ADR. |
| KF-013 | AI provider adapters (later) | Proposed | User opts in and selects provider; keys stored in OS vault; usage/cost notice; offline core unchanged. |
| KF-014 | Structured UI state (later) | Proposed | Scoped UI Automation snapshot with opaque IDs, redaction and size bounds; stale IDs rejected; screenshots opt-in. |
| KF-015 | AI actions (later) | Proposed | Structured proposals validated in core, scoped permissions, explicit confirmation for sensitive actions, stop button and local redacted audit. |
| KF-016 | Plugins (later) | Proposed | Versioned manifest with declared capabilities, reject incompatible extensions and default-deny unauthorized actions. |

## Non-goals for MVP
Voice assistants, arbitrary control of the PC, unattended agents, marketplace, paid hosting, cross-platform parity, arbitrary code execution, online sync and commercial distribution are not MVP requirements.
