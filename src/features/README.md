# Feature contribution areas

The initial UI reads its contribution map from `catalog.ts`. These entries are
roadmap descriptions only; they do not grant access to desktop APIs or claim
that a feature is implemented.

When a feature is ready to become code, keep its domain logic in a focused
module and keep operating-system access behind a narrow adapter. Update the
matching requirement and backlog item before expanding the UI. New Tauri
capabilities must be explicit, minimal, and reviewed with the security model.

Good next steps include the pet manifest, window adapter, profile storage,
accessibility review, and PT-BR localization. The backlog lists their
dependencies so contributors can work in parallel once the shell contracts are
settled.
