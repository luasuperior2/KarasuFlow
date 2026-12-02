# Verification plan

KF-001/B01 remain in progress. A Cloud cross-build produced Windows x64 artifacts, but the application has not been opened or installed on Windows. This is a verification plan plus the evidence below, not Windows runtime acceptance.

## KF-001 / B01 — Cloud Windows x64 cross-build (2026-12-02)

- Environment: Debian 13 x86_64, Rust 1.92.0, target `x86_64-pc-windows-gnu`, MinGW GCC 14.2.0, NSIS 3.11. MinGW and NSIS packages were extracted under `/tmp`; no system package installation, GitHub Actions, paid build service or user-PC build was used.
- `npm ci --no-audit --no-fund` completed. `npm run build` passed TypeScript checking and Vite production bundling. A MinGW hello-world smoke compile produced a PE32+ x86-64 executable.
- `npm run tauri -- build --target x86_64-pc-windows-gnu --no-sign --ci --verbose -- --locked` completed with exit code 0. Tauri warns that cross-platform compilation is experimental. NSIS completed with warnings 5202, 5050 and 6040; the installer was unsigned.
- Test executable: `src-tauri/target/x86_64-pc-windows-gnu/release/karasuflow.exe`, 18,582,915 bytes, SHA-256 `dc60270f9efc56fe0e11a9f65b1ba847f36a85e8044d035a434abbf11d1c52ea`. `WebView2Loader.dll` is required alongside the executable.
- NSIS installer: `src-tauri/target/x86_64-pc-windows-gnu/release/bundle/nsis/KarasuFlow_0.1.0_x64-setup.exe`, 4,181,812 bytes, SHA-256 `81623b9e7d2a16be10cee2ee1dddc66d3b166fd2025554620cccb55621e433ed`. Configured for current-user installation.
- The repository defines no JavaScript test script or Rust `#[test]` cases. The Windows PE format and architecture were inspected in Cloud; Windows launch, install, upgrade and uninstall remain untested.

- Unit: profile serialization, malformed manifests, path traversal rejection, normalized geometry/clamping, policy denial, action validation and cancellation.
- Integration: mock platform adapter; workspace restore when a window is missing, resized display or access denied; failure recovery; migration and corrupted settings.
- Windows smoke: launch/exit, pet toggle, save/restore, restart persistence, clean install/uninstall; Windows version, artifact hash and reproduction steps recorded.
- Security: injected UI text is never interpreted as instructions; unknown/stale IDs denied; sensitive action confirmation; credential redaction; network disabled for basic modes.
- Accessibility: keyboard navigation, focus, reduced motion, screen reader labels.
- Performance: document hardware, OS, build mode, interval and process tree; sample idle CPU and total working set for 60 seconds after warm-up. Compare to KF-012; report misses.
- Release gate: relevant unit/integration checks pass, Windows smoke evidence attached, no unresolved high-impact security defects, known limitations documented. Failed/missing checks are blockers, not passes.
