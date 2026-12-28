# STD-0005: Pull Request Convention

| Metadata | Value |
|---|---|
| Status | Active |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-23 |
| Updated At | 2026-12-28 |

## Overview

Defines pull request titles, review evidence, and integration gates.

## Goals

Trace changes to authorized work and give reviewers consistent evidence for integration.

## Non-Goals

Issue intake, commit syntax, and release procedures.

## Scope

Pouch implementation and stable release pull requests.

## Terminology

Implementation review evaluates work before delivery. Final integration review evaluates merge readiness during `integrate`.

## Standards

Pull request titles MUST use the following format. The brackets around `!` indicate a conditional marker.

```text
[<ticket-id>] <type>(<scope>)[!]: <summary>
```

- Titles MUST use an actual identifier from [STD-0006](STD-0006-issue-convention.md), one type from [STD-0001](STD-0001-commit-convention.md) excluding `merge`, and one bare scope value from [STD-0003](STD-0003-label-convention.md). Put `!` after the scope for a breaking change and describe the impact in Breaking Changes.
- Each implementation pull request MUST reference exactly one authorized implementation ticket, inherit its applicable labels, and use its assigned milestone under [STD-0004](STD-0004-milestone-convention.md). Follow [STD-0006](STD-0006-issue-convention.md) for references and closure.
- Implementation pull requests MUST target `develop`. Stable release pull requests MUST target `main` from `develop`, following [STD-0002](STD-0002-branch-convention.md).
- Authors MUST use the template matching the work type and preserve its section order and checklists. On GitHub, select it with the `template` query parameter using the filename.
  - [Documentation](../../.github/PULL_REQUEST_TEMPLATE/documentation.md)
  - [Feature](../../.github/PULL_REQUEST_TEMPLATE/feature.md)
  - [Bug](../../.github/PULL_REQUEST_TEMPLATE/bug.md)
  - [Maintenance](../../.github/PULL_REQUEST_TEMPLATE/maintenance.md)
  - [Performance](../../.github/PULL_REQUEST_TEMPLATE/performance.md)
- The `delivery` skill MUST create review-ready pull requests by default.
- Follow the [established workflow](../../AGENTS.md). Before merging, `integrate` MUST verify satisfied acceptance criterions, passing validation, completed independent implementation review, DCO compliance, fulfilled documentation and changelog obligations, and resolution of blocking findings. Final integration review and recorded owner approval MUST be completed before merging and MUST remain integration gates outside the author checklist.
- Determine the approval path from the PR author recorded by GitHub and the verified project owner identity. If owner authorship cannot be verified, apply the contributor-authored path. In both paths, record the independent verdict for the exact final head SHA and explicit owner integration authorization covering the reviewed inputs before submission.
  - **Owner-authored PRs.** Require a passing independent agent final review against that head. The owner authorization MUST explicitly approve the current PR revision for the procedural approval required by STD-0003. No native GitHub approving review is required by this path.
  - **Contributor-authored PRs.** Require passing independent final review and an eligible non-author approving review on GitHub for the current PR revision in addition to explicit owner integration authorization.
- Procedural owner authorization and independent agent review do not create a GitHub approving review, change GitHub's merge decision, or eliminate the residual race. An independent agent verdict is limited to the reviewed revision and evidence. Every native GitHub review requirement and other applicable repository protection still applies to both paths. Stop if a mandatory native requirement cannot be satisfied.
- Integration MUST use a GitHub PR merge request conditioned on the reviewed head SHA. An authorized submitter MUST serialize integration so only one operation is active at a time, including reconciliation of uncertain outcomes. Use GitHub-native enforcement wherever supported and operationally available and preserve every applicable repository protection.
- Immediately before submission, verify the PR, its destination and live target tip, source head, exact reviewed candidate, approval evidence for the applicable path, current owner authorization, independent final review verdict, and all applicable quality gates. Changes to reviewed inputs before submission invalidate the affected evidence and require renewed validation and applicable review and approval.
- Head conditioning protects the reviewed head. The base, destination, approvals, and other conditions can still change between verification and GitHub processing. Procedural verification and serialization reduce that time-of-check/time-of-use risk and do not provide transactional atomicity.
- Before recording completion, verify GitHub recorded the original PR as merged and that the actual destination and resulting merge commit match the reviewed inputs, including ordered parents, tree, custom metadata, and genuine DCO sign-off. Check available evidence for approval withdrawal or gate invalidation before merge completion. A discrepancy or observed invalidation is an integration incident. Suspend further integration, preserve evidence, notify the owner, and reconcile the actual remote state before any retry, corrective action, or completion transition.
- Integration MUST use the non-fast-forward merge commit convention in [STD-0001](STD-0001-commit-convention.md). Squash and rebase merging are prohibited.
- The `integrate` skill MUST close the implementation ticket only after successful integration. The `cleanup` skill MUST delete successfully merged implementation branches.

## Exceptions

A draft MAY be used when early feedback is needed. All merge gates apply.

## Enforcement

During delivery, verify title, ticket, labels, milestone, branch routing, and template completeness. During integration, verify the required evidence and approval before merging and confirm successful integration before closing the ticket. During cleanup, verify the branch was successfully integrated before deletion.

## References

- [ADR-0005](../decisions/ADR-0005-pull-request-convention.md), governing decision.
- [GitHub pull request templates](https://docs.github.com/en/communities/using-templates-to-encourage-useful-issues-and-pull-requests/creating-a-pull-request-template-for-your-repository), template location and selection.
