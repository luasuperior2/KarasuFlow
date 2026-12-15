# Examples

Sample data files. Every file here is checked by the test suite, so they stay valid as formats change.

| Path | What it is | Check it |
|---|---|---|
| `pets/karasu-crow/` | Placeholder pet pack (KF-003) | `cargo run -p karasuflow-cli -- pet examples/pets/karasu-crow` |
| `profiles/study.json` | Workspace profile with two windows (KF-005/006) | `cargo run -p karasuflow-cli -- profile examples/profiles/study.json` |
| `routines/morning.json` | Local routine (KF-007) | `cargo run -p karasuflow-cli -- routine examples/routines/morning.json` |
| `routines/grants.json` | Permissions that allow the routine (KF-008) | add it as a second argument to the command above |
| `ui-state.example.json` | Structured UI snapshot for future KarasuAI work (KF-014) | `cargo run -p karasuflow-cli -- ui-state examples/ui-state.example.json` |

`ui-state.example.json` is an illustrative data shape. It is not a live snapshot or a protocol guarantee. IDs are opaque and scoped to one snapshot; real implementations must redact sensitive fields and validate actions locally. See KF-014/015.
