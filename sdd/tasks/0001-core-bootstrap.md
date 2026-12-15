# Task: Core library, CLI and contributor kit

- Issue: none (maintainer bootstrap)
- Requirements: KF-003, KF-004, KF-005, KF-006, KF-007, KF-008, KF-009, KF-014
- Status: Implemented (unit-tested; no Windows verification)

## Problem
The repository had specifications but no code, so newcomers had nothing to build, test or extend, and every backlog item was blocked on B01.

## Scope
- `crates/core`: geometry, workspace profiles and restore planning, profile store, pet manifest validation, policy and routines, UI snapshots, platform trait with a mock.
- `crates/cli`: `karasu` command that validates pet packs, profiles, routines (with a dry-run preview) and UI snapshots.
- Example data for each format, checked by tests.
- CI on Linux and Windows; `CLAUDE.md`; updated SDD, architecture, contributing guide; good first issues list.

## Non-goals
Tauri shell, Windows adapter, pet renderer, any AI or network code.

## Design
See ARCHITECTURE.md (Core modules) and ADR-007/ADR-008.

## Security and privacy
JSON read from files rejects unknown fields, text fields and lists have size limits, and files over 1 MiB are refused before parsing. Pet frame paths must be relative, use `/`, contain no `..` and resolve inside the pack (symlinks included). Profile file names are derived from a slug, so names cannot escape the store folder. Policy is default deny; there is no shell action. UI snapshots redact password fields and strip control characters.

## Tests
`cargo test --workspace`: 55 tests passing (50 core, 5 CLI) on Linux with Rust 1.97.0. `cargo clippy --workspace --all-targets -- -D warnings` and `cargo fmt --all --check` clean. Windows CI result: see the pull request.

## Follow-ups
See docs/GOOD_FIRST_ISSUES.md.
