# Decision records

| ADR | Status | Decision / rationale |
|---|---|---|
| ADR-001 | Proposed | Windows-first, Tauri 2/Rust/TypeScript to balance native controls and UI flexibility; verify memory and overlay behavior. |
| ADR-002 | Proposed | Offline-first; cloud/AI optional and user-funded. No mandatory backend. |
| ADR-003 | Proposed | Declarative pets and typed routines before external executable plugins. |
| ADR-004 | Proposed | Cloud-first reproducible Windows builds without mandatory local SDK or reliance on paid CI. |
| ADR-005 | Proposed | MIT license for original work; review dependency and asset licensing before redistribution. |
| ADR-006 | Proposed | Structured UI snapshots before screenshots; compare real token usage and correctness, no unmeasured savings claims. |
| ADR-007 | Proposed | Core-first Rust workspace: `karasuflow-core` holds all platform-independent logic (geometry, profiles, store, pet manifests, policy, UI state) behind a `WindowProvider` trait, so most work can be built and tested on any OS and the Windows adapter and Tauri shell stay thin. |
| ADR-008 | Proposed | CI on GitHub Actions for Linux and Windows (fmt, clippy, tests, CLI on examples). Actions minutes are free for public repositories; the workflow has no secrets, read-only permissions and cancels superseded runs. Packaging (B02) remains a separate, manual-first job. |

For new ADRs record context, alternatives, decision, consequences, security implications and verification. Update status only after maintainer review.

## ADR-007 — Core-first workspace
- Context: the desktop shell needs Windows and a WebView to build, which slows down contributors on Linux/macOS and makes reviews hard.
- Alternatives: start with the Tauri shell (B01) and grow logic inside it; or split logic into a library first.
- Decision: a Cargo workspace with `crates/core` (no OS, network or UI code) and `crates/cli` (data-file checker). OS access goes through `platform::WindowProvider`; `MockWindowProvider` serves tests.
- Consequences: most backlog items become testable anywhere; the Windows adapter and shell must not duplicate core rules.
- Security: every type read from files (profiles, pet manifests, routines, grants, UI snapshots) uses `deny_unknown_fields`, and text fields have size limits; `unsafe` is forbidden by workspace lints. Types an adapter produces (`Display`, `LiveWindow`) are trusted to the adapter.
- Verification: `cargo test --workspace` on Linux and Windows in CI.

## ADR-008 — Continuous integration
- Context: ADR-004 asked not to rely on paid CI. GitHub Actions is free for public repositories, and contributors need fast feedback.
- Decision: one workflow, two runners (ubuntu, windows), triggered on pull requests and pushes to `main`; superseded runs are cancelled.
- Consequences: if the repository becomes private, revisit cost. CI results are evidence only for what they run; they are not Windows smoke tests of the app.
