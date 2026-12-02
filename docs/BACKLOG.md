# Community backlog

Proposed work items. Each item should become an issue after triage. Contributors may propose new ideas. Dependencies are explicit; starter tasks should only be labeled ready when prerequisites exist. See the [issue tracker](https://github.com/luasuperior2/KarasuFlow/issues) for active work.

| ID | Task | Difficulty | Status | Depends on / acceptance |
|---|---|---|---|---|
| B01 | Bootstrap Tauri/Rust/TypeScript shell | Medium | In progress | KF-001; launch and exit smoke test |
| B02 | Reproducible Windows build | Medium | Proposed | B01; pinned toolchain, artifact and build log |
| B03 | Declarative crow pet and animation states | Medium | Proposed | B01; original or licensed art, idle/move, hide |
| B04 | Pet manifest validation | Medium | Proposed | B03; reject invalid assets and traversal |
| B05 | Windows enumeration adapter | Medium | Proposed | B01; visible windows and denied-access cases |
| B06 | Workspace geometry and restore | Medium | Proposed | B05; clamp missing/off-screen windows |
| B07 | Local profiles and migration | Medium | Proposed | B06; persistence and recovery tests |
| B08 | Reduced-motion and keyboard controls | Starter | Proposed | B01/B03; manual accessibility checklist |
| B09 | PT-BR locale integration | Starter | Proposed | B01; real interface strings and fallback tests |
| B10 | Additional licensed pet pack | Starter | Proposed | B04; manifest and attribution |
| B11 | Multi-monitor layout support | Medium | Proposed | B06; mixed-DPI and removed-monitor tests |
| B12 | Local Pomodoro and reminder module | Medium | Proposed | B01; timer cancellation and local persistence |
| B13 | CPU/RAM status module | Medium | Proposed | B01; bounded sampling and documented accuracy |
| B14 | Safe routine editor | Medium | Proposed | B06; KF-007/008 and policy tests |
| B15 | Ollama/local-agent adapter | Advanced | Proposed | AI contract approved; timeout and consent tests |
| B16 | OpenAI/Anthropic provider adapters | Advanced | Proposed | AI contract approved; BYOK and no secret logs |
| B17 | Compact Windows UI Automation state | Advanced | Proposed | Security design approved; size limit, redaction, stale IDs |
| B18 | Token/context benchmark | Medium | Proposed | B17; compare screenshot and structured workflows on same tasks |
| B19 | Plugin capability specification | Advanced | Proposed | B14; threat model and versioning review |
| B20 | Pet editor | Advanced | Proposed | B04; export valid non-executable packs |
| B21 | Linux/macOS feasibility | Advanced | Proposed | Stable core; document platform differences, no unsupported claims |

New ideas welcome: submit a proposal explaining user need, expected behavior, dependencies, safety/privacy and tests. Do not create trivial or duplicate work merely to increase contribution counts.
