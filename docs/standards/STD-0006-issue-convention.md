# STD-0006: Issue Convention

| Metadata | Value |
|---|---|
| Status | Active |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-23 |
| Updated At | 2026-12-24 |

## Overview

Defines public intake, implementation ticket authorization, and issue closure.

## Goals

Collect actionable reports and tie implementation to an independently reviewed and authorized plan.

## Non-Goals

Label vocabulary, milestone definitions, and private vulnerability handling after submission.

## Scope

Pouch public reports and implementation tickets.

## Terminology

A public report (`kind:report`) describes an observation or request. An implementation ticket (`kind:implementation`) records the plan and its authorization once granted.

## Standards

- Public reports MUST use the applicable [issue form](../../.github/ISSUE_TEMPLATE). Each form MUST default to `kind:report`, its matching type label, and `status:needs-triage`. Forms MUST collect intake information without requiring an internal implementation plan.
- Vulnerability reports MUST go through private reporting. The [issue chooser](../../.github/ISSUE_TEMPLATE/config.yml) MUST direct reporters to GitHub’s private reporting channel. That channel MUST be enabled before public intake opens.
- Only `plan` MAY create implementation tickets. Create the GitHub issue first, then set the final title to `[POUCH-XXXXX] <Summary>` using the assigned issue number padded with leading zeros to five digits, such as `POUCH-00042` for issue 42. Preserve the full issue number if it exceeds five digits.
- Implementation tickets MUST use the [implementation template](../../.agents/skills/plan/references/implementation.md) and follow hybrid planning. Specify ordered, actionable steps and explicit constraints. Allow implementation choices within the authorized scope and use TDD with Red–Green–Refactor where applicable.
- Apply labels and milestones under [STD-0003](STD-0003-label-convention.md) and [STD-0004](STD-0004-milestone-convention.md). Follow the approved status transitions and blocker recovery rules in [STD-0003](STD-0003-label-convention.md).
- Before assigning `status:ready`, record independent plan review and owner authorization. Each ticket MUST have an assignee before implementation begins.
- Track the implementation issue lifecycle with [native GitHub issue planning statuses](https://docs.github.com/en/rest/repos/planning-statuses), independently of `status:*` labels. Verify the repository offers the required values and report missing access or support as a blocker. Use Backlog during ticket creation and plan approval, In Progress when implementation begins, In Review when the PR opens and throughout review and approval, and Done only after confirmed integration. Use GitHub's native spelling (`In progress`, `In review`) when setting values. Setting Done closes the issue as completed. Verify the lifecycle after updates, including those that can trigger automatic status changes, such as assignment. Preserve the lifecycle while blocked. Do not create labels or Projects to represent these values.
- Reference originating public reports when applicable. Multiple reports MAY reference the same implementation ticket.
- The `integrate` skill MUST close implementation tickets only after successful integration and originating reports only when their concerns are fully resolved. Use plain issue references in pull requests and commits. Automatic closing keywords and links that trigger closure outside `integrate` are prohibited.

## Exceptions

Not applicable.

## Enforcement

During triage, verify the report’s classification. Before implementation, verify the identifier against the issue number, plan, review, authorization, labels, milestone, and assignee. Before closure, verify integration and evaluate resolution for each originating report.

## References

- [ADR-0006](../decisions/ADR-0006-issue-convention.md), governing decision.
- [STD-0005](STD-0005-pull-request-convention.md), delivery and integration gates.
- [AGENTS.md](../../AGENTS.md), workflow and authorization boundaries.
- [GitHub issue form syntax](https://docs.github.com/en/communities/using-templates-to-encourage-useful-issues-and-pull-requests/syntax-for-issue-forms) and [chooser configuration](https://docs.github.com/en/communities/using-templates-to-encourage-useful-issues-and-pull-requests/configuring-issue-templates-for-your-repository).
- [GitHub private vulnerability reporting](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/report-privately) and [automatic issue closure](https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/linking-a-pull-request-to-an-issue).
