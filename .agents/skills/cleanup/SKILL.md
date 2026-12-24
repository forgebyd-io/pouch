---
name: cleanup
description: Synchronize Pouch develop and remove a successfully merged implementation branch and its temporary resources.
disable-model-invocation: true
---

# Cleanup

## Entry conditions

Start after `integrate`, on explicit invocation or authorization to run consecutive stages. Read [AGENTS.md](../../../AGENTS.md). Verify the PR merge, the ticket's completed state and applicable lifecycle synchronization from `integrate`, and the exact local and remote branches associated with that ticket under [STD-0002](../../../docs/standards/STD-0002-branch-convention.md).

## Procedure

1. Inspect the checkout and branch tips for unrelated or unmerged work. Work directly in `pouch/` without worktrees. Fetch the verified remote, switch to `develop` when safe, and synchronize with remote `develop` by fast-forward only. Verify local and remote `develop` resolve to the same commit before deletion.
2. Verify each remaining implementation branch tip is contained in the synchronized `develop`. Delete only the local and remote implementation branches verified as merged. Make remote deletion conditional on the ref still matching the verified tip.
3. Remove temporary resources attributable to this implementation when safe and authorized. Verify the current branch, synchronization, removal results, and working tree cleanliness.

## Exit conditions

The checkout is on synchronized `develop` and the merged implementation branches and applicable temporary resources are removed. Report the result and stop.

## Failure handling

Preserve dirty or unrelated changes, divergent history, any branch with unmerged commits, and resources of uncertain ownership. Stop before an unsafe operation and report the specific blocker. On partial cleanup, verify actual state and resume only outstanding safe operations. Report outstanding lifecycle obligations to `integrate`.
