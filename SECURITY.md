# Security policy

Pre-alpha; no supported release exists yet. Report vulnerabilities privately through GitHub Private Vulnerability Reporting once enabled. If unavailable, request a private contact without posting exploit details, secrets or personal data. Do not publish sensitive evidence in public issues.

Threats: malicious plugins, unsafe automation, prompt injection from UI/file text, credential exposure, arbitrary file access, stale target IDs, path traversal in pet assets and accidental sensitive actions. Deny by default; validate structured actions locally; use user-scoped access, explicit consent, revocation, cancellation and redacted local logs. Never bypass OS privilege boundaries. Secrets belong in OS credential storage, not manifests, screenshots, logs or Git. Plugin execution and AI computer control are future features pending review.

No unrestricted shell tool in the MVP. No hidden background screen capture or telemetry. Screenshots and external AI data transfer must be opt-in with a clear purpose. Treat all model output and third-party content as untrusted.
