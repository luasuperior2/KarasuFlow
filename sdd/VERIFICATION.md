# Verification plan

No runtime tests have been executed; this is a plan.

- Unit: profile serialization, malformed manifests, path traversal rejection, normalized geometry/clamping, policy denial, action validation and cancellation.
- Integration: mock platform adapter; workspace restore when a window is missing, resized display or access denied; failure recovery; migration and corrupted settings.
- Windows smoke: launch/exit, pet toggle, save/restore, restart persistence, clean install/uninstall; Windows version, artifact hash and reproduction steps recorded.
- Security: injected UI text is never interpreted as instructions; unknown/stale IDs denied; sensitive action confirmation; credential redaction; network disabled for basic modes.
- Accessibility: keyboard navigation, focus, reduced motion, screen reader labels.
- Performance: document hardware, OS, build mode, interval and process tree; sample idle CPU and total working set for 60 seconds after warm-up. Compare to KF-012; report misses.
- Release gate: relevant unit/integration checks pass, Windows smoke evidence attached, no unresolved high-impact security defects, known limitations documented. Failed/missing checks are blockers, not passes.
