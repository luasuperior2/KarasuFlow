<p align="center"><img src="assets/karasu.svg" width="100" alt="KarasuFlow concept logo"></p>

# KarasuFlow

**Your desktop. Your rules.**

An open-source, modular desktop companion for Windows: animated pets, workspace profiles, local automation and optional bring-your-own AI. Basic features are designed to work offline without an account, ads or a hosted service.

[Português](README.pt-BR.md) · [Roadmap](ROADMAP.md) · [Contributing](CONTRIBUTING.md) · [Architecture](ARCHITECTURE.md) · [SDD](sdd/README.md)

> **Status: pre-alpha.** The platform-independent core library and a data-checking CLI build and pass their tests. There is no desktop app, installer or tested Windows build yet.

## Vision
- **KarasuPet:** optional animated companions, with community-created characters.
- **KarasuDesk:** save and restore window layouts and workspace profiles.
- **KarasuActions:** user-configured local routines.
- **KarasuAI:** optional provider adapters and local agents; structured UI state when available, screenshot fallback only when authorized.
- **KarasuPlugins / KarasuStudio:** permission-scoped extensions and mascot authoring, proposed for later releases.

Windows is the first target. Tauri 2, Rust and TypeScript are proposed, subject to validation. Linux and macOS are community proposals, not promises.

## Get involved
Pick something from the [good first issues](docs/GOOD_FIRST_ISSUES.md) list, or browse the [roadmap](ROADMAP.md) and [backlog](docs/BACKLOG.md). Open an issue using the feature proposal template before starting substantial work. You can also propose features not on the roadmap. No issue is reserved for any specific contributor. Contributions should be useful, reviewed, tested and attributable to their real authors.

## Development
You need [Rust via rustup](https://rustup.rs); the pinned version installs itself. No Windows SDK is needed for the core.

```
git clone https://github.com/luasuperior2/KarasuFlow
cd KarasuFlow
cargo test --workspace                                       # run all tests
cargo run -p karasuflow-cli -- pet examples/pets/karasu-crow  # check a pet pack
cargo run -p karasuflow-cli -- routine examples/routines/morning.json examples/routines/grants.json
```

| Path | What it is |
|---|---|
| `crates/core` | Geometry, workspace profiles and restore planning, profile storage, pet manifests, permissions and routines, UI snapshots |
| `crates/cli` | `karasu`, a command that validates pet packs, profiles, routines and UI snapshots |
| `examples/` | Sample data, kept valid by the tests |
| `sdd/` | Requirements (with current status), decisions, verification plan, task specs |

The desktop shell (B01) and the Windows adapter (B05) are the next big milestones. AI agents: start at [AGENTS.md](AGENTS.md).

## License
MIT for original repository code and documentation; third-party assets and dependencies retain their own licenses. See [LICENSE](LICENSE). Never redistribute artwork or characters without the necessary rights.
