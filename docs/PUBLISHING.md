# Maintainer bootstrap checklist

- Public GitHub repository created at luasuperior2/KarasuFlow. Name search is not trademark clearance.
- Verify README, license and issue forms render correctly.
- Enable Issues, optionally Discussions, and Private Vulnerability Reporting; configure maintainer contact, branch protections and review rules as appropriate.
- Review MIT licensing and the proposed technical decisions. Create actual issues after triage, marking dependencies and ready work clearly. Default labels bug/enhancement are referenced in forms; verify they exist.
- Done: labels `good first issue`, `help wanted`, `design` and `art` exist, and every item in [GOOD_FIRST_ISSUES.md](GOOD_FIRST_ISSUES.md) has an issue (#7–#20, plus #1, #3, #4). Open new ones with the **Ready task** form.
- Check that the CI workflow runs on pull requests (Settings → Actions → allow actions) and consider requiring it in branch protection.
- Implement B01 and B02 next; do not advertise a runnable app before verified Windows artifacts exist.
- Invite developers to useful work, without quotas, artificial submissions or promises of acceptance.
