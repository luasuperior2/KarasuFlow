<p align="center"><img src="assets/karasu.svg" width="100" alt="KarasuFlow concept logo"></p>

# KarasuFlow

**Your desktop. Your rules.**

An open-source, modular desktop companion for Windows: animated pets, workspace profiles, local automation and optional bring-your-own AI. Basic features are designed to work offline without an account, ads or a hosted service.

[Português](README.pt-BR.md) · [Roadmap](ROADMAP.md) · [Contributing](CONTRIBUTING.md) · [Architecture](ARCHITECTURE.md) · [SDD](sdd/README.md)

> **Status: planning / bootstrap (pre-alpha).** This repository currently contains specifications and contribution infrastructure, not a runnable application. No installer or tested Windows build is available yet.

## Vision
- **KarasuPet:** optional animated companions, with community-created characters.
- **KarasuDesk:** save and restore window layouts and workspace profiles.
- **KarasuActions:** user-configured local routines.
- **KarasuAI:** optional provider adapters and local agents; structured UI state when available, screenshot fallback only when authorized.
- **KarasuPlugins / KarasuStudio:** permission-scoped extensions and mascot authoring, proposed for later releases.

Windows is the first target. Tauri 2, Rust and TypeScript are proposed, subject to validation. Linux and macOS are community proposals, not promises.

## Get involved
Start with the [roadmap](ROADMAP.md) and [backlog](docs/BACKLOG.md). Open an issue using the feature proposal template before starting substantial work. You can also propose features not on the roadmap. No issue is reserved for any specific contributor. Contributions should be useful, reviewed, tested and attributable to their real authors.

## Development
The executable scaffold and reproducible Windows build are the first implementation milestones. See [SDD](sdd/README.md) for acceptance criteria. No development commands are provided yet because no buildable app exists.

## License
MIT for original repository code and documentation; third-party assets and dependencies retain their own licenses. See [LICENSE](LICENSE). Never redistribute artwork or characters without the necessary rights.
