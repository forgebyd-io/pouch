---
name: integrate
description: Verify final Pouch integration gates, obtain owner approval, merge, and synchronize ticket completion.
disable-model-invocation: true
---

# Integrate

## Entry conditions

Start after `delivery`, on explicit invocation or authorization to run consecutive stages. Read [AGENTS.md](../../../AGENTS.md). Verify the implementation PR, its `develop` target, and the linked authorized ticket. Reconcile the PR, ticket, and issue lifecycle before resuming. Apply the approval invalidation rules in [STD-0003](../../../docs/standards/STD-0003-label-convention.md) before checking other gates. Work directly in `pouch/` without worktrees. If already merged, verify the merge before resuming completion synchronization.

## Procedure

1. Verify acceptance evidence, required checks, independent implementation review, DCO, documentation and changelog obligations, and resolution of blocking findings under [STD-0002](../../../docs/standards/STD-0002-branch-convention.md) and [STD-0005](../../../docs/standards/STD-0005-pull-request-convention.md). Obtain passing independent final review and explicit recorded owner approval to merge the reviewed revision. Verify separately the owner's recorded approval for each applicable document transition. Route substantive corrections through authorized `implement` and `delivery` with fresh review and validation. Obtain authorization for any scope expansion.
2. After approval, apply the applicable document transitions under the category READMEs and [common documentation conventions](../../../docs/README.md#convention). Synchronize status, updated date, reciprocal supersession references where applicable, and category indexes. Consult the [roadmap lifecycle](../../../docs/roadmaps/README.md#milestone-lifecycle) and [STD-0004](../../../docs/standards/STD-0004-milestone-convention.md). Reconcile issue references and completion against the GitHub milestone and actual merge evidence. Record In Progress from verified implementation start. Prepare a completion update for the current ticket as part of its own merge only. If that ticket is the final outstanding one, prepare Completed for that same merge only after verifying all other associated tickets are integrated and all deliverables and acceptance criterions are satisfied by the candidate merge. Keep the live GitHub milestone open.
3. Create dedicated atomic, DCO-signed lifecycle commits under [STD-0001](../../../docs/standards/STD-0001-commit-convention.md). Before pushing commits that invalidate approval, return both items to `status:in-review`. Push the commits to the implementation branch. Keep lifecycle edits separate from implementation commits. Use subjects such as `docs(repository): record requirement approval` or `docs(repository): synchronize roadmap milestone status`. On retry, reuse verified lifecycle commits and correct any stale milestone or document evidence before proceeding.
4. Revalidate the resulting head and base, including the exact lifecycle diff, required checks, DCO, and current milestone assignments and completion evidence. If head, base, or milestone evidence changes, reassess the candidate before merging. Refresh affected independent review and verify that PR approval and explicit owner merge approval still cover the resulting revision. Renew invalidated approval and return both labels to `status:in-review` as required by [STD-0003](../../../docs/standards/STD-0003-label-convention.md). Once all gates pass, apply the approval transition in STD-0003 if still outstanding. Verify both labels are `status:ready-to-merge` and the issue lifecycle is In Review. Use a mechanism that conditionally merges the verified head and enforces current base and quality gates, with a non-fast-forward merge commit and genuine DCO sign-off under STD-0001. Stop if the available mechanism cannot satisfy all requirements.
5. Verify the PR merged and the compliant merge commit integrated the reviewed head into remote `develop`. Synchronize completion evidence and set both labels to `status:merged`. Set the issue lifecycle to Done and verify it closed as completed under [STD-0006](../../../docs/standards/STD-0006-issue-convention.md). Close originating reports only after verifying all their concerns are resolved. Verify the merged roadmap and all milestone completion evidence before closing an applicable GitHub milestone.

## Exit conditions

Report the merge commit, issue and PR status, issue closure, and applicable document, milestone, and originating report outcomes. Stop unless `cleanup` is authorized.

## Failure handling

Keep ordinary review discussions and requested revisions in `status:in-review`. For a blocking failure before merge, synchronize both labels to `status:blocked` and preserve the issue lifecycle under STD-0003. Record the blocker and prior state, restore the appropriate status after resolution, and repeat affected checks, reviews, and approvals. If merge or synchronization is interrupted, verify the remote merge state first. After a confirmed merge, resume only unfinished synchronization, preserving verified completion and reporting any remaining blocker.
