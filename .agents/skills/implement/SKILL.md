---
name: implement
description: Implement and validate an authorized Pouch ticket and obtain independent implementation review.
disable-model-invocation: true
---

# Implement

## Entry conditions

Start after `plan`, on explicit invocation or authorization to run consecutive stages. Read [AGENTS.md](../../../AGENTS.md). Verify the ticket is `status:ready`, or `status:in-progress` when resuming this stage. Verify its identifier, assignee, approved scope, recorded plan review and owner authorization, and resolved dependencies under [STD-0006](../../../docs/standards/STD-0006-issue-convention.md). Verify repository state and preserve existing changes.

For corrections returned by `integrate`, re-enter on the existing implementation branch in `status:in-review` or `status:ready-to-merge`. Verify the existing PR. When corrections invalidate approval, return both items to `status:in-review` under [STD-0003](../../../docs/standards/STD-0003-label-convention.md) and retain the In Review issue lifecycle. Apply the same implementation and review gates to the corrected diff.

## Procedure

1. In `pouch/`, verify the `develop` baseline and create and switch to the ticket branch from it under [STD-0002](../../../docs/standards/STD-0002-branch-convention.md). On retry, verify and reuse the ticket branch. Work without worktrees. When implementation begins, replace `status:ready` with `status:in-progress` and set the issue lifecycle to In Progress. Record evidence of the start. Consult the [roadmap lifecycle](../../../docs/roadmaps/README.md#milestone-lifecycle) and prepare any applicable In Progress transition, issue reference, metadata, and index updates on the implementation branch for dedicated delivery under [STD-0004](../../../docs/standards/STD-0004-milestone-convention.md).
2. Follow the authorized steps and applicable accepted architecture, decisions, and standards. Where TDD applies, demonstrate the expected failure, implement the smallest passing change, then refactor and rerun checks. Update affected documentation and indexes using the [document templates](../../../docs/templates/README.md). Leave approval-related transitions for `integrate`.
3. Run mandatory and ticket-specific validation. Map acceptance criterions to evidence and submit the exact diff and validation results to the read-only `reviewer`. Resolve blocking findings and refresh affected validation and review after changes.

## Exit conditions

Leave the reviewed changes on the implementation branch in `status:in-progress`, or keep the issue and PR in the applicable review status for returned corrections. Report deviations, blockers, validation results, and the independent verdict. Do not commit or push. Stop unless `delivery` is authorized.

## Failure handling

Pause on unresolved dependencies, unsafe checkout state, scope conflicts, failed gates, or unavailable independent review. Preserve changes and obtain owner authorization for scope changes. Follow the blocker recovery rules in STD-0003 and recheck affected evidence.
