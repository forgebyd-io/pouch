---
name: plan
description: Create a reviewed and owner-authorized Pouch implementation ticket.
disable-model-invocation: true
---

# Plan

## Entry conditions

Start on explicit invocation or authorization to run consecutive stages. Read [AGENTS.md](../../../AGENTS.md) and work directly in `pouch/` without worktrees. Identify the requested outcome, applicable roadmap milestone, and GitHub repository. Verify access to the native issue planning statuses required by [STD-0006](../../../docs/standards/STD-0006-issue-convention.md) before creating or advancing a ticket.

## Procedure

1. Consult the applicable [roadmap](../../../docs/roadmaps/README.md), [requirements](../../../docs/requirements/README.md), [architectures](../../../docs/architectures/README.md), [accepted ADRs](../../../docs/decisions/README.md), and [active STDs](../../../docs/standards/README.md). Delegate technical uncertainties to the read-only `researcher` and resolve conflicts through the primary agent.
2. Fill the [implementation template](references/implementation.md) with ordered, actionable steps, constraints, dependencies, acceptance criterions, and validation evidence to collect. Plan Red–Green–Refactor where applicable. Leave implementation choices open within scope.
3. Create the issue once, or resume the existing ticket after verifying its identity. Open a new ticket with `status:open` and issue lifecycle Backlog using [STD-0006](../../../docs/standards/STD-0006-issue-convention.md). Update its title using the actual assigned issue number. Apply labels under [STD-0003](../../../docs/standards/STD-0003-label-convention.md), assign the roadmap-backed milestone under [STD-0004](../../../docs/standards/STD-0004-milestone-convention.md), and link applicable originating reports with plain references.
4. Give the exact ticket plan and governing evidence to the read-only `reviewer`. Resolve blocking findings and obtain a passing review of the final plan. Record the review and explicit owner authorization on the ticket before replacing `status:open` with `status:ready`. Ensure the ticket has an assignee before implementation. After assignment and plan approval, restore Backlog if GitHub advanced it automatically, and verify the resulting lifecycle. Identify applicable document approvals and record the milestone assignment for roadmap synchronization during integration.

## Exit conditions

Verify the ready ticket is in Backlog. Verify its identifier, metadata, review, and recorded authorization. Report the ticket and stop unless `implement` is authorized.

## Failure handling

Keep the ticket from advancing while prerequisites, review, or authorization are missing. Report the blocker and the last completed operation. If creation or a metadata update is uncertain, reconcile GitHub state before retrying to avoid duplicate issues. Follow the blocker recovery rules in STD-0003.
