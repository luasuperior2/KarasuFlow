# Architecture — v0.1 (in progress)

Status: the platform-independent core and a validation CLI exist and are unit-tested. The desktop shell, Windows adapter, pet renderer and AI adapters are not built yet. No performance claims.

## Boundaries
- UI: TypeScript with a minimal web UI framework chosen in the scaffold ADR; Tauri 2 windows, settings and optional pet overlay. *(not started, B01)*
- Core (`crates/core`, **exists**): Rust library with typed contracts, platform-independent policy checks, geometry and configuration. No OS, network or UI code, so it builds and tests on any platform.
- Windows adapter (`crates/windows`, planned): Win32/UI Automation for window enumeration, bounds and restoration; implements `platform::WindowProvider`. Filter protected, elevated and inaccessible windows; do not bypass OS access controls.
- Workspace store (`core::store`, **exists**): versioned local JSON, one file per profile, atomic writes, corrupt-file quarantine. The app passes the OS application data directory. No secrets in profiles.
- Pet engine: local declarative sprite manifests and bounded animation states; no executable pet scripts in the MVP. Manifest validation **exists** (`core::pet`); the renderer does not.
- Automation (`core::policy`, **exists**): typed allowlisted actions, dry-run preview, explicit capability grants, cancellation and per-step outcomes. AI is not required for basic routines. A persisted audit log is still to do.
- AI adapters (later): BYOK or user-owned local agent, minimal UI state, redaction, bounded context and optional screenshots. API usage may cost money; subscriptions are not assumed to include API access. The snapshot format and its sanitizer exist (`core::ui_state`).
- Plugin API (later): manifest, protocol version, requested capabilities, compatibility and isolation; no arbitrary native code in the main process by default.

## Core modules
| Module | Purpose | Requirements |
|---|---|---|
| `geometry` | Rects, displays, normalized placement, clamping, display choice | KF-005 |
| `workspace` | Profile format, capture, restore planning, applying a plan through an adapter | KF-005, KF-006 |
| `store` | Profile files: save, load, list, rename, delete, atomic writes, recovery | KF-006, KF-009 |
| `pet` | Pet pack manifest parsing, path safety, asset checks | KF-003 |
| `policy` | `Action`, `Capability`, `Grants`, `evaluate`, `Routine`, `run_routine`, `CancelToken` | KF-007, KF-008 |
| `ui_state` | Bounded UI snapshot, redaction, snapshot-scoped IDs | KF-014 |
| `platform` | `WindowProvider` trait and `MockWindowProvider` | KF-004 contract |

Restoring a layout: the adapter lists displays and windows → `workspace::plan_restore` builds a plan (a dry run the UI can show) → the caller checks an `apply_profile` action with `policy::evaluate` → `workspace::apply_plan` asks the adapter to move each window and reports failures one by one. `apply_plan` does not check grants itself, so the app (or `run_routine`'s executor) must call `evaluate` first.

## Layout
```
crates/core/         # domain logic and policy             (exists)
crates/cli/          # `karasu` data-file checker          (exists)
crates/windows/      # platform adapter                    (planned)
crates/plugin-api/   # versioned contracts                 (later)
app/                 # UI, settings, pet renderer          (planned, B01)
src-tauri/           # desktop packaging                   (planned, B01)
packages/contracts/  # shared JSON Schemas                 (planned)
examples/            # sample data, validated by tests     (exists)
assets/pets/         # licensed pet packs                  (planned)
sdd/                 # specifications and verification     (exists)
```

## Trust model
UI and AI output are untrusted. Core validates every action, including target identity and permissions at execution time. Treat text in windows/files/web pages as data, not commands. Never send raw credentials, hidden windows or screen captures without consent. Use OS-protected credential storage; redact audit logs. Reject unknown actions and stale target IDs. No unrestricted shell, admin escalation, arbitrary file deletion, automated purchases or data exfiltration in the MVP.

## Build strategy
Cloud-first. The core and CLI build with plain `cargo` on Linux, macOS and Windows, so contributors need no Windows SDK to work on them. CI runs on GitHub Actions, which is free for public repositories, on Linux and Windows (ADR-008). Windows packaging of the desktop app (B02) still needs a pinned toolchain, a documented cloud runner and downloadable artifacts. No build is claimed until actual execution and verification. Initial performance budgets are targets in the SDD, not measurements.
