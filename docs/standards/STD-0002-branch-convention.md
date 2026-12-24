# STD-0002: Branch Convention

| Metadata | Value |
|---|---|
| Status | Active |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-23 |
| Updated At | 2026-12-23 |

## Overview

Defines Pouch branch names, roles, and lifecycle.

## Goals

Make implementation branches traceable to authorized tickets and keep development and stable release history distinct.

## Non-Goals

Pull request content, issue formats, and release procedures.

## Scope

Permanent and implementation branches in the Pouch repository.

## Terminology

An implementation branch carries work for one authorized implementation ticket. A base branch receives changes from a source branch.

## Standards

- `develop` MUST be the permanent development branch. `main` MUST be the permanent stable release branch.
- Each authorized implementation ticket MUST have one implementation branch created from `develop`.
- The name MUST follow `<type>/<issue-id>/<summary>`. The first component MUST exactly match the value of the ticket's `type:<value>` label from [STD-0003](STD-0003-label-convention.md). The second MUST use the ticket's uppercase identifier. The third MUST be a lowercase kebab-case summary, as in `feature/POUCH-00001/initialize-postgresql-driver`.
- Contributors MUST work directly within `pouch/` and MUST NOT use Git worktrees.
- Implementation pull requests MUST target `develop`. Stable release pull requests MUST use `develop` as the source and `main` as the target.
- Implementation branches MUST NOT be deleted before successful integration.

## Exceptions

The permanent branches use their fixed names. Authorized scaffolding MAY proceed without an implementation branch when the ticket or Git infrastructure is unavailable.

## Enforcement

Before integration, verify the branch name against the ticket and its type label, the branch origin, and the source and target branches. Correct violations before integration. Verify successful integration before deleting an implementation branch.

## References

- [ADR-0002](../decisions/ADR-0002-branch-convention.md), governing decision.
- [AGENTS.md](../../AGENTS.md), checkout and scaffolding boundaries.
- [STD-0001](STD-0001-commit-convention.md), integration merge rules.
