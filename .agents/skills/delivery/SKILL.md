---
name: delivery
description: Commit and push reviewed Pouch changes and open the implementation pull request.
disable-model-invocation: true
---

# Delivery

## Entry conditions

Start after `implement`, on explicit invocation or authorization to run consecutive stages. Read [AGENTS.md](../../../AGENTS.md). Verify the authorized ticket is `status:in-progress`, or linked to an existing PR in `status:in-review` or `status:ready-to-merge` when resuming delivery or handling a review event. Verify the implementation branch. For an existing PR, reconcile both labels and the In Review issue lifecycle on entry. Apply [STD-0003](../../../docs/standards/STD-0003-label-convention.md) immediately if approval has been invalidated, even if validation is stale. For a review-only event, assess document obligations and perform step 4 without committing or pushing.

For corrections returned by `integrate` and reviewed through `implement`, re-enter in `status:in-review` or `status:ready-to-merge`. Verify and update the existing implementation branch and PR, and refresh the PR evidence. Before pushing corrections that invalidate approval, return both items to `status:in-review`.

## Procedure

1. Work directly in `pouch/` without worktrees. On retry, reuse verified commits and the existing PR. Confirm independent implementation review and passing validation cover the changes being delivered. Stage only remaining authorized changes and create atomic commits under [STD-0001](../../../docs/standards/STD-0001-commit-convention.md), with verified ticket, milestone, changelog metadata, and genuine contributor DCO sign-off. Commit any prepared roadmap synchronization separately.
2. Verify the committed diff matches the reviewed and validated work, then push the implementation branch. Create or update the review-ready PR targeting `develop` under [STD-0002](../../../docs/standards/STD-0002-branch-convention.md) and [STD-0005](../../../docs/standards/STD-0005-pull-request-convention.md). Select the matching [PR template](../../../.github/PULL_REQUEST_TEMPLATE/) and preserve its section order and checklist.
3. Synchronize the ticket and PR references, applicable labels, and milestone under [STD-0003](../../../docs/standards/STD-0003-label-convention.md), [STD-0004](../../../docs/standards/STD-0004-milestone-convention.md), and [STD-0006](../../../docs/standards/STD-0006-issue-convention.md). Use plain issue references. Verify the review-ready PR and its metadata. On creation, label the PR `status:in-review`, synchronize the ticket to that label, and set its issue lifecycle to In Review under STD-0006. Check that approval-related document transitions are reserved for integration.
4. On review events or re-entry, apply the approval and invalidation rules in STD-0003 to both items. Record explicit PR approval for the reviewed revision and verify applicable gates, including current independent implementation review and passing validation, before setting `status:ready-to-merge`. Final integration review and explicit owner approval to merge remain mandatory under STD-0005.

## Exit conditions

Report the delivered commits, PR, and verified issue lifecycle and synchronized issue and PR labels. Stop unless `integrate` is authorized.

## Failure handling

Stop before delivery if review or validation is stale or a DCO sign-off is unavailable. If a commit, push, or PR operation fails or its result is uncertain, reconcile local and remote state before retrying. Preserve unrelated work and resume from the last verified operation. If the ticket already advanced, confirm the delivered PR and report its current state. Follow the blocker recovery rules in STD-0003.
