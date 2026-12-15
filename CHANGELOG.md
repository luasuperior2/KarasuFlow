# Changelog

## Unreleased
- Added `karasuflow-core`: geometry, workspace profiles and restore planning, profile store with atomic writes and corrupt-file recovery, pet manifest validation, default-deny policy and routines with cancel, UI snapshot redaction and stale-ID checks, and the `WindowProvider` platform trait with a mock.
- Added `karasuflow-cli` (`karasu`) to validate pet packs, profiles, routines (dry run) and UI snapshots.
- Added example pet pack, profile, routine and grants, all checked by tests.
- Profile store: a corrupt, oversized or non-UTF-8 file is quarantined instead of being overwritten or blocking `load_all`; load, rename and delete match the exact profile name. `store::quarantine` is public for settings and grants files.
- Profile capture clamps windows to their display, so far off-screen or minimized windows no longer fail the whole capture. Placements reject unknown fields and overlong display IDs.
- `UiSnapshot::sanitize` always returns a snapshot that passes `validate`.
- Added CI on Linux and Windows, `CLAUDE.md`, task spec template, good first issues list, ADR-007 and ADR-008; updated SDD status.
- Initial project vision, architecture, SDD, roadmap and contribution templates published.
- Runtime implementation, build, repository configuration and release verification remain pending.
