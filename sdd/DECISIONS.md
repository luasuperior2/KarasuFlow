# Decision records

| ADR | Status | Decision / rationale |
|---|---|---|
| ADR-001 | Proposed | Windows-first, Tauri 2/Rust/TypeScript to balance native controls and UI flexibility; the bootstrap follows this proposal provisionally. Verify memory and overlay behavior before treating the stack as validated. |
| ADR-002 | Proposed | Offline-first; cloud/AI optional and user-funded. No mandatory backend. |
| ADR-003 | Proposed | Declarative pets and typed routines before external executable plugins. |
| ADR-004 | Proposed | Cloud-first reproducible Windows builds without mandatory local SDK or reliance on paid CI. |
| ADR-005 | Proposed | MIT license for original work; review dependency and asset licensing before redistribution. |
| ADR-006 | Proposed | Structured UI snapshots before screenshots; compare real token usage and correctness, no unmeasured savings claims. |
| ADR-007 | Proposed | Use Vite and plain TypeScript/DOM for the first shell to avoid selecting a UI framework before the feature contracts exist. Revisit if an implemented module needs a component framework, with bundle size, accessibility and contributor onboarding considered. |

For new ADRs record context, alternatives, decision, consequences, security implications and verification. Update status only after maintainer review.

## ADR-007 — provisional bootstrap UI

- **Status:** Proposed; the initial shell uses this choice provisionally.
- **Context:** The first milestone needs a small navigable desktop shell, while the feature contracts and interaction patterns are still open.
- **Alternatives:** Add React, Vue or Svelte now, or use browser DOM APIs with TypeScript and Vite.
- **Decision:** Start with TypeScript/DOM and Vite, with feature descriptions in a separate catalog.
- **Consequences:** The shell has few dependencies and a small surface area. More complex features may become harder to organize; contributors can propose a framework once a concrete module justifies it.
- **Security:** The shell avoids dynamic code evaluation, remote UI assets and Tauri command permissions. Any future bridge or framework must preserve least privilege.
- **Verification:** Smoke-test navigation and keyboard access in the desktop shell. Revisit the choice when a feature proposal demonstrates a need for a component framework.
