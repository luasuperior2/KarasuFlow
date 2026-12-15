# Contributing

Welcome! Developers, designers, translators and testers are welcome. English or Portuguese proposals are accepted. Useful work matters more than PR counts.

## Your first contribution in 15 minutes
1. Install Rust with [rustup](https://rustup.rs).
2. Fork and clone the repository, then run `cargo test --workspace`. Everything should pass.
3. Pick an item from [good first issues](docs/GOOD_FIRST_ISSUES.md) and comment on its issue that you are taking it.
4. Make the change with a test. Before pushing, run:
   ```
   cargo fmt --all
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   ```
5. Open a PR and paste the commands and their results in the template.

Not a Rust developer? Pet art, translations, docs, JSON Schemas and testing on Windows are all welcome.

## The full process
1. Read the README, SDD, roadmap and security policy.
2. Find an issue or open a feature proposal. Discuss major changes first and check for duplicates. Claim a task by commenting; maintainers can reopen inactive work after discussion. For medium or advanced work, write a short spec from [sdd/tasks/TEMPLATE.md](sdd/tasks/TEMPLATE.md).
3. Fork the repo, create a focused branch, implement and test. Do not commit secrets, binaries of unknown provenance, copyrighted assets without permission or unrelated changes.
4. Open a PR with problem, linked issue, affected requirement IDs, test commands/results, limitations and security impact. If AI assisted, disclose material assistance and personally understand, review and test the result. Follow any applicable upstream licenses.
5. Respond to review. Merge depends on usefulness, quality, compatibility and safety, never on contributor targets.

Do not submit fabricated identities, automated bulk PRs, duplicate/trivial changes, misleading test evidence or reciprocal approval schemes. No payment or reward is promised for a merge.

New ideas are welcome even if not on the roadmap. Keep scope manageable; extensions are preferred for optional features. All contributions must be licensed compatibly with MIT. See [governance](GOVERNANCE.md) and [code of conduct](CODE_OF_CONDUCT.md).
