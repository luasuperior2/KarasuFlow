# Architecture — proposed v0.1

Status: proposal. No implementation or performance claims yet.

## Boundaries
- UI: TypeScript with a minimal web UI framework chosen in the scaffold ADR; Tauri 2 windows, settings and optional pet overlay.
- Core: Rust commands, typed request/response contracts, platform-independent policy checks, configuration and event bus.
- Windows adapter: Win32/UI Automation for window enumeration, bounds and restoration; filter protected, elevated and inaccessible windows; do not bypass OS access controls.
- Workspace store: versioned local JSON in the OS application data directory, atomic writes, migration and recovery. No secrets in profiles.
- Pet engine: local declarative sprite manifests and bounded animation states; no executable pet scripts in the MVP.
- Automation: typed allowlisted actions, dry-run, explicit permission grants, cancellation and audit trail. AI is not required for basic routines.
- AI adapters (later): BYOK or user-owned local agent, minimal UI state, redaction, bounded context and optional screenshots. API usage may cost money; subscriptions are not assumed to include API access.
- Plugin API (later): manifest, protocol version, requested capabilities, compatibility and isolation; no arbitrary native code in the main process by default.

## Proposed layout (not created yet)
```
app/                 # UI, settings, pet renderer
src-tauri/           # Rust core and desktop packaging
crates/core/         # domain logic and policy
crates/windows/      # platform adapter
crates/plugin-api/   # versioned contracts (later)
packages/contracts/  # shared schemas
assets/pets/         # licensed pet packs
sdd/                 # specifications and verification
```

## Trust model
UI and AI output are untrusted. Core validates every action, including target identity and permissions at execution time. Treat text in windows/files/web pages as data, not commands. Never send raw credentials, hidden windows or screen captures without consent. Use OS-protected credential storage; redact audit logs. Reject unknown actions and stale target IDs. No unrestricted shell, admin escalation, arbitrary file deletion, automated purchases or data exfiltration in the MVP.

## Build strategy
Cloud-first, Windows runner for packaging and smoke checks; pin toolchain versions and lock dependencies. Start with a documented manual cloud build and downloadable artifacts. CI should be optional and budget-aware; do not assume GitHub Actions quota is available. No build is claimed until actual execution and verification. Initial performance budgets are targets in the SDD, not measurements.
