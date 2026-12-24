# STD-0001: Commit Convention

| Metadata | Value |
|---|---|
| Status | Active |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-23 |
| Updated At | 2026-12-23 |

## Overview

Defines the required structure, metadata, and integration behavior for Pouch commits.

## Goals

Keep history reviewable and traceable, and record release impact and contribution attestations.

## Non-Goals

Changelog publication and release procedures.

## Scope

All Pouch commits, including merge commits and authorized scaffolding.

## Terminology

The subject is the first line of the commit message. DCO is the Developer Certificate of Origin, attested by the contributor through `Signed-off-by`.

## Standards

Use the following order, omitting optional lines and sections when unused. Brackets mark the conditional `!`. Pipes separate allowed changelog values.

```text
<type>(<scope>)[!]: <summary>

<details>

BREAKING CHANGE: <explanation>

Ticket: <ticket-id>
Milestone: <milestone-id>
Changelog: <Added|Changed|Removed|Fixed|Deprecated|Security|Skip>
Reference: <#<n>, ADR-XXXX, PRD-XXXX, STD-XXXX>

Signed-off-by: <name> <email>
```

- Each subject MUST specify exactly one type and exactly one scope. Allowed types are `feat`, `fix`, `docs`, `perf`, `refactor`, `test`, `build`, `ci`, `style`, `chore`, `revert`, and `merge`. Use the bare scope value from [STD-0003](STD-0003-label-convention.md).
- The summary MUST use imperative phrasing and lowercase, with no trailing period. The full subject MUST be at most 72 characters.
- Each commit MUST be atomic and logically grouped. Details and references MAY be included. The `Reference` field takes comma-separated GitHub references (`#<n>`) or ADR, PRD, and STD identifiers.
- Ticket-driven commits MUST include `Ticket` with the actual ticket identifier and `Milestone` with its assigned milestone's full identifier from [STD-0004](STD-0004-milestone-convention.md).
- Every commit MUST include one `Changelog` value from the format and a genuine DCO sign-off. The sign-off MUST use the attesting contributor's name and email. Contributors MUST NOT fabricate metadata or sign-off identities.
- A breaking change MUST include both `!` after the scope and a `BREAKING CHANGE:` explanation. Use these markers only for breaking changes.
- Integration MUST create a non-fast-forward merge commit. Squash and rebase merging are prohibited. Actual merge commits MUST use `merge(repository)` and `Changelog: Skip`. The `merge` type MUST NOT be used for other commits.

## Exceptions

Authorized scaffolding MAY omit `Ticket` and `Milestone`. All other rules apply.

## Enforcement

Before integration, check message structure, metadata against the associated work, and the DCO sign-off for each commit. Review the diff for atomicity and verify the integration commit has multiple parents. Correct violations before accepting the affected commits.

## References

- [ADR-0001](../decisions/ADR-0001-commit-convention.md), governing decision and technical sources.
- [STD-0002](STD-0002-branch-convention.md), branch roles and integration targets.
