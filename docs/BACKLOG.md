# Community backlog

Proposed work items. Each item should become an issue after triage. Contributors may propose new ideas. Dependencies are explicit; starter tasks should only be labeled ready when prerequisites exist. Items that are ready now, without B01, are in [GOOD_FIRST_ISSUES.md](GOOD_FIRST_ISSUES.md). B04 (manifest validation) and the logic parts of B06/B07 exist in `crates/core`; what is left there is wiring them to the app. See the [issue tracker](https://github.com/luasuperior2/KarasuFlow/issues) for active work.

| ID | Task | Difficulty | Depends on / acceptance |
|---|---|---|---|
| B01 | Bootstrap Tauri/Rust/TypeScript shell | Medium | KF-001; launch and exit smoke test |
| B02 | Reproducible Windows build | Medium | B01; pinned toolchain, artifact and build log |
| B03 | Declarative crow pet and animation states | Medium | B01; original or licensed art, idle/move, hide |
| B04 | Pet manifest validation | Medium | B03; reject invalid assets and traversal |
| B05 | Windows enumeration adapter | Medium | B01; visible windows and denied-access cases |
| B06 | Workspace geometry and restore | Medium | B05; clamp missing/off-screen windows |
| B07 | Local profiles and migration | Medium | B06; persistence and recovery tests |
| B08 | Reduced-motion and keyboard controls | Starter | B01/B03; manual accessibility checklist |
| B09 | PT-BR locale integration | Starter | B01; real interface strings and fallback tests |
| B10 | Additional licensed pet pack | Starter | B04; manifest and attribution |
| B11 | Multi-monitor layout support | Medium | B06; mixed-DPI and removed-monitor tests |
| B12 | Local Pomodoro and reminder module | Medium | B01; timer cancellation and local persistence |
| B13 | CPU/RAM status module | Medium | B01; bounded sampling and documented accuracy |
| B14 | Safe routine editor | Medium | B06; KF-007/008 and policy tests |
| B15 | Ollama/local-agent adapter | Advanced | AI contract approved; timeout and consent tests |
| B16 | OpenAI/Anthropic provider adapters | Advanced | AI contract approved; BYOK and no secret logs |
| B17 | Compact Windows UI Automation state | Advanced | Security design approved; size limit, redaction, stale IDs |
| B18 | Token/context benchmark | Medium | B17; compare screenshot and structured workflows on same tasks |
| B19 | Plugin capability specification | Advanced | B14; threat model and versioning review |
| B20 | Pet editor | Advanced | B04; export valid non-executable packs |
| B21 | Linux/macOS feasibility | Advanced | Stable core; document platform differences, no unsupported claims |

New ideas welcome: submit a proposal explaining user need, expected behavior, dependencies, safety/privacy and tests. Do not create trivial or duplicate work merely to increase contribution counts.
