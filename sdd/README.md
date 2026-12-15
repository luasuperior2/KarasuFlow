# Software Design & Development (SDD)

Version 0.1 — proposed baseline. English is the public collaboration language; Portuguese translations are welcome. The SDD is the source of truth for scope and acceptance criteria. Every change updates affected requirements, tests and decisions. The backlog is a set of proposals, not an obligation to implement all of them.

## Workflow
1. Define problem, non-goals and affected requirement IDs in an issue. For medium or advanced work, add a spec in `sdd/tasks/` from the template.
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
- [Good first issues](../docs/GOOD_FIRST_ISSUES.md)
- [Task specs](tasks/) — one short spec per non-trivial change, from [the template](tasks/TEMPLATE.md)

Status vocabulary: Proposed → Accepted → In progress → Implemented → Verified. Blocked is explicit; include the blocker. Current status per requirement is in the table at the end of [REQUIREMENTS.md](REQUIREMENTS.md).
