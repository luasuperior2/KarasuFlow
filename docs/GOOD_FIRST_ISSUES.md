# Good first issues

Ready-to-pick tasks for new contributors. Each one is small, has a clear "done when", and builds on code that already exists in `crates/core` or `crates/cli`. Each item has a GitHub issue: comment there to say you are taking it.

How to start any of them: read [CONTRIBUTING.md](../CONTRIBUTING.md), run `cargo test --workspace`, then open a small PR that links the issue and lists the commands you ran.

Labels: `good first issue` (a few hours), `help wanted` (a few days), `design` (needs discussion before code).

## Starter — Rust (`good first issue`)

### GFI-01 · `--json` output for the `karasu` CLI (issue #7)
Add a `--json` flag so each command prints a machine-readable result (`{"ok": true, ...}` or `{"ok": false, "issues": [...]}`) instead of text. Useful for editors and CI.
- Files: `crates/cli/src/main.rs`
- Done when: every command supports `--json`; tests cover one success and one failure per command; README of `examples/` shows an example.

### GFI-02 · Persist permission grants (KF-008, issue #8)
Save and load `policy::Grants` as `grants.json` using `store::write_atomic`, with the same corrupt-file quarantine as profiles (`store::quarantine`). Missing file means "nothing granted".
- Files: `crates/core/src/policy.rs` or a new `crates/core/src/grants_store.rs`
- Done when: round-trip, missing-file and corrupt-file tests pass; unknown capabilities in the file are rejected.

### GFI-03 · App settings file (KF-009, KF-011, issue #9)
Add a versioned `Settings` type (`pet_enabled`, `reduced_motion`, `language`, `schema_version`) with defaults, validation and atomic save/load, reusing `store::write_atomic`.
- Files: new `crates/core/src/settings.rs`
- Done when: defaults load when the file is missing; corrupt files are quarantined; unknown fields are rejected; tests cover all three.

### GFI-04 · Profile migration hook (KF-009, issue #10)
Introduce a small migration step so a future `schema_version: 2` can upgrade v1 files. Add a test-only v0 → v1 example to prove the path works, without changing the current format.
- Files: `crates/core/src/workspace.rs`
- Done when: unsupported versions still fail with a clear error; the migration function is tested; ADR note added to `sdd/DECISIONS.md`.

### GFI-05 · Randomized tests for window clamping (KF-005, issue #11)
Write tests that generate many rectangles and displays (a simple deterministic pseudo-random generator is fine, no new dependency) and assert that `geometry::clamp_to` always returns a rectangle fully inside the work area and never larger than it.
- Files: `crates/core/src/geometry.rs`
- Done when: at least 10,000 generated cases run in under a second; edge cases near `i32::MIN/MAX` are included.

### GFI-06 · `karasu restore-preview` command (KF-005, issue #12)
Add a CLI command that takes a profile and a "screen" JSON file (displays + open windows, the shape of `MockWindowProvider`) and prints the restore plan: which window moves where, which saved windows had no match, which went to a fallback display.
- Files: `crates/cli/src/main.rs`, new example in `examples/screens/`
- Done when: the example screen and `examples/profiles/study.json` produce a readable plan; tests cover an unmatched window and a missing display.

### GFI-07 · Pomodoro timer state machine (B12, issue #13)
A pure, clock-injected timer in the core: start, pause, resume, skip, cancel, with work/break lengths. No threads, no OS calls; the caller passes the current time.
- Files: new `crates/core/src/pomodoro.rs`
- Done when: state transitions and cancellation are unit-tested; invalid durations are rejected.

### GFI-08 · Routine audit log entries (KF-007, KF-015, issue #14)
Turn the `StepOutcome` list from `policy::run_routine` into append-only, redacted log lines (timestamp passed in, action type, outcome; no window titles). Keep the last N entries.
- Files: `crates/core/src/policy.rs` or new `audit.rs`
- Done when: tests show redaction, the size cap and that denied steps are logged.

## Starter — contracts and docs (`good first issue`)

### GFI-09 · JSON Schema for pet manifests (KF-003, issue #15)
Write `packages/contracts/pet-manifest.schema.json` matching `core::pet::PetManifest` (required fields, limits, `additionalProperties: false`). Add a Rust test that checks the schema file parses and lists the same required fields.
- Done when: editors can validate `examples/pets/karasu-crow/manifest.json` against it.

### GFI-10 · JSON Schemas for profiles, routines and grants (issue #16)
Same as GFI-09 for `workspace::Profile`, `policy::Routine` and `policy::Grants`.
- Done when: the three schemas exist and every file in `examples/` matches them.

### GFI-11 · Portuguese translation of CONTRIBUTING (pt-BR, issue #17)
Create `CONTRIBUTING.pt-BR.md` and link it from both READMEs.
- Done when: the translation covers every section and stays short.

### GFI-12 · Architecture diagram (issue #18)
Add a Mermaid diagram to `ARCHITECTURE.md` showing UI → core → platform adapter, the policy check and the trust boundary.
- Done when: it renders on GitHub and matches the "Core modules" table.

## Starter — art (`good first issue`)

### GFI-13 · Better Karasu crow frames (B03, issue #3)
Redraw the placeholder frames in `examples/pets/karasu-crow/` (original work, MIT or CC BY 4.0). Keep 32×32 or propose a new size in the manifest.
- Done when: `cargo run -p karasuflow-cli -- pet examples/pets/karasu-crow` passes and the license/author fields are updated.

### GFI-14 · Optional `sleep` and `wave` states (issue #19)
Add optional states to the example pack and document in `crates/core/src/pet.rs` which states are required and which are optional.
- Done when: the pack validates and the doc comment lists the states.

## Medium (`help wanted`)

### M-01 · Windows window enumeration adapter (B05, KF-004, issue #4)
Create `crates/windows` implementing `platform::WindowProvider` with the `windows` crate: list visible top-level windows and monitors, skip cloaked/tool windows and our own, report `AccessDenied` instead of escalating. Build only on Windows (`cfg(windows)`), keep the core unchanged.
- Done when: CI builds it on `windows-latest`; manual test notes list the Windows version and a few real apps.

### M-02 · Tauri 2 shell (B01, KF-001, issue #1)
Scaffold `app/` and `src-tauri/` with a tray icon and an empty settings window that calls into `karasuflow-core`. Record the UI framework choice as an ADR first.
- Done when: launch and exit work on Windows without orphan processes; build steps are documented.

### M-03 · Pet renderer prototype (KF-002, issue #20)
Render a validated pet pack in a transparent window (or, first, in a plain web page) using the manifest's states and fps, with a "reduced motion" switch.
- Done when: idle and move animate; reduced motion stops animation; the pack is validated with `core::pet` before loading.

## How these were chosen
They follow the [backlog](BACKLOG.md) and the status table in [REQUIREMENTS.md](../sdd/REQUIREMENTS.md). New ideas are welcome too: open a **Feature proposal**. Please do not split work into trivial PRs to raise contribution counts.
