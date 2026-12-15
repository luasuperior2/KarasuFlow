# Verification plan

Unit tests for the core and CLI exist and run in CI. Everything else below is still a plan: no Windows, integration, accessibility or performance checks have been run.

- Unit: profile serialization, malformed manifests, path traversal rejection, normalized geometry/clamping, policy denial, action validation and cancellation.
- Integration: mock platform adapter; workspace restore when a window is missing, resized display or access denied; failure recovery; migration and corrupted settings.
- Windows smoke: launch/exit, pet toggle, save/restore, restart persistence, clean install/uninstall; Windows version, artifact hash and reproduction steps recorded.
- Security: injected UI text is never interpreted as instructions; unknown/stale IDs denied; sensitive action confirmation; credential redaction; network disabled for basic modes.
- Accessibility: keyboard navigation, focus, reduced motion, screen reader labels.
- Performance: document hardware, OS, build mode, interval and process tree; sample idle CPU and total working set for 60 seconds after warm-up. Compare to KF-012; report misses.
- Release gate: relevant unit/integration checks pass, Windows smoke evidence attached, no unresolved high-impact security defects, known limitations documented. Failed/missing checks are blockers, not passes.

## What runs today
| Check | Command | Covers |
|---|---|---|
| Unit tests | `cargo test --workspace` | geometry, profiles, restore planning, store (atomic write, recovery, rename collisions), pet manifests and path traversal, policy (default deny, stale IDs, routines, cancel), UI snapshots (redaction, stale snapshots), CLI |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings` | code quality |
| Format | `cargo fmt --all --check` | style |
| Example data | `cargo run -p karasuflow-cli -- <pet|profile|routine|ui-state> <path>` | every file in `examples/` |

Record the command and its actual output in each PR. A green CI run is evidence for these checks only.
