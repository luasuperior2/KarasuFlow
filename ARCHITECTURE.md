# Architecture — proposed v0.1

Status: proposal. The initial shell follows this architecture provisionally; no performance claims have been measured.

## Boundaries
- UI: TypeScript/DOM shell with Vite; no UI framework selected yet. Tauri 2 windows, settings and optional pet overlay are planned.
- Core: Rust commands, typed request/response contracts, platform-independent policy checks, configuration and event bus.
- Windows adapter: Win32/UI Automation for window enumeration, bounds and restoration; filter protected, elevated and inaccessible windows; do not bypass OS access controls.
- Workspace store: versioned local JSON in the OS application data directory, atomic writes, migration and recovery. No secrets in profiles.
- Pet engine: local declarative sprite manifests and bounded animation states; no executable pet scripts in the MVP.
- Automation: typed allowlisted actions, dry-run, explicit permission grants, cancellation and audit trail. AI is not required for basic routines.
- AI adapters (later): BYOK or user-owned local agent, minimal UI state, redaction, bounded context and optional screenshots. API usage may cost money; subscriptions are not assumed to include API access.
- Plugin API (later): manifest, protocol version, requested capabilities, compatibility and isolation; no arbitrary native code in the main process by default.

## Initial source layout
```
src/                 # TypeScript shell and feature catalog
src/features/        # contribution boundaries and module descriptions
src-tauri/           # minimal Rust/Tauri host and capability declarations
assets/              # repository artwork and future licensed assets
sdd/                 # specifications and verification
```

Only the desktop host and roadmap shell exist so far. The feature catalog is
descriptive; the domain core, Windows adapter, workspace store, pet renderer,
automation and AI integrations remain future work. Keep each contribution
small and put privileged operating-system work behind narrow adapters when
those contracts are approved.

## Trust model
UI and AI output are untrusted. When implemented, the core will validate every action, including target identity and permissions at execution time. Treat text in windows/files/web pages as data, not commands. Never send raw credentials, hidden windows or screen captures without consent. Use OS-protected credential storage; redact audit logs. Reject unknown actions and stale target IDs. No unrestricted shell, admin escalation, arbitrary file deletion, automated purchases or data exfiltration in the MVP. The initial Tauri window declares no privileged frontend capabilities.

## Build strategy
Cloud-first, Windows runner for packaging and smoke checks; pin toolchain versions and lock dependencies. Start with a documented manual cloud build and downloadable artifacts. CI should be optional and budget-aware; do not assume GitHub Actions quota is available. No build is claimed until actual execution and verification. Initial performance budgets are targets in the SDD, not measurements.
