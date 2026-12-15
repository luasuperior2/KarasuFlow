# Roadmap

Planning, not a commitment to dates. Runtime features are not usable yet; the core library implements and tests the platform-independent parts (see the status table in [REQUIREMENTS](sdd/REQUIREMENTS.md)).

| Phase | Scope | Exit gate |
|---|---|---|
| 0.0 | Public repository, docs, proposals | Documentation reviewed and community intake ready |
| 0.0.1 | Core library, `karasu` CLI, CI on Linux and Windows, good first issues | Unit tests green in CI; maintainer review |
| 0.1 | Desktop shell, pet toggle, settings, window enumeration, profiles and restore | KF-001–006, 009–012 verified; downloadable Windows build |
| 0.2 | Typed local routines, permission controls, community pet packs | KF-007–008 verified |
| 0.3 | Extension contract, accessibility improvements, optional multi-monitor enhancements | Security review and compatibility tests |
| 0.4 | Optional user-owned AI adapters and structured UI state | KF-013–015 verified; measured token/latency comparison |
| Later | Pet editor, plugin catalog, platform ports, voice | Community proposals and separate security reviews |

Community can propose alternatives at any phase. Ship a useful minimum, leave honest unsolved problems open and avoid unnecessary scope. See [backlog](docs/BACKLOG.md) and [good first issues](docs/GOOD_FIRST_ISSUES.md).
