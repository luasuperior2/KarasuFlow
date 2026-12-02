# Software Design & Development (SDD)

Version 0.1 — proposed baseline. English is the public collaboration language; Portuguese translations are welcome. The SDD is the source of truth for scope and acceptance criteria. Every change updates affected requirements, tests and decisions. The backlog is a set of proposals, not an obligation to implement all of them.

## Workflow
1. Define problem, non-goals and affected requirement IDs in an issue.
2. Agree on scope and architecture; record breaking decisions as ADRs.
3. Implement a small coherent change on a branch/fork.
4. Add tests, run relevant checks, record evidence and limitations.
5. Review security, privacy, compatibility and licenses; merge only after review.
6. Update SDD status and changelog. Never mark a build or test as passed without evidence.

## Documents
- [Requirements and acceptance criteria](REQUIREMENTS.md)
- [Verification plan](VERIFICATION.md)
- [Decision record](DECISIONS.md)
- [Architecture](../ARCHITECTURE.md)
- [Roadmap](../ROADMAP.md)
- [Community backlog](../docs/BACKLOG.md)

Status vocabulary: Proposed → Accepted → In progress → Implemented → Verified. Blocked is explicit; include the blocker. As of bootstrap, KF-001/B01 are In progress and all other runtime requirements are Proposed.
