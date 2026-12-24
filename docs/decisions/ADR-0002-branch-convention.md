# ADR-0002: Branch Convention

| Metadata | Value |
|---|---|
| Status | Accepted |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-23 |
| Updated At | 2026-12-23 |

## Context

Pouch separates development from stable releases and needs to associate implementation branches with authorized tickets.

## Decision Drivers

Make branch purpose and ownership discoverable, keep release routing predictable, and work from the project's single checkout.

## Considered Alternatives

- A single permanent branch simplifies routing but combines ongoing development and stable release history.
- Free-form topic names are easy to create but require an external lookup to identify the ticket or work type.
- Two permanent branches and one structured branch per ticket expose purpose and ownership, with additional branch lifecycle steps.

## Decision

Use `develop` for development and `main` for stable releases. Branch from `develop` once per authorized implementation ticket, using the issue's type label and ticket identifier in the branch name. Perform the work directly in `pouch/`.

## Rationale

The ticket identifier and shared type vocabulary tie each branch to its authorization. Implementation integration into `develop` keeps it available for further development, and promotion from `develop` to `main` provides a dedicated path for stable releases.

## Consequences

Contributors must switch branches within the checkout and keep implementation branches until successful integration. Stable releases require a separate promotion from `develop`.

## References

- [STD-0002](../standards/STD-0002-branch-convention.md), branch naming and lifecycle.
- [STD-0003](../standards/STD-0003-label-convention.md), type vocabulary.
- [STD-0001](../standards/STD-0001-commit-convention.md), merge requirements.
- [Git reference naming rules](https://git-scm.com/docs/git-check-ref-format).
