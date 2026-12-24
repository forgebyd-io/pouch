# ADR-0001: Commit Convention

| Metadata | Value |
|---|---|
| Status | Accepted |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-23 |
| Updated At | 2026-12-23 |

## Context

Pouch needs commit history that can support review, changelog preparation, and traceability to approved work.

## Decision Drivers

Keep commits independently understandable, record breaking changes explicitly, preserve contributor attestations, and retain integration history.

## Considered Alternatives

- Free-form messages reduce authoring effort but require readers to infer intent and traceability.
- Squash merging produces a shorter history and discards individual commit boundaries from the target branch. Rebase merging keeps separate changes while rewriting commits and omitting the merge boundary.
- Structured messages with non-fast-forward merge commits preserve both the original commits and their integration point, with more metadata to maintain.

## Decision

Adopt typed, single-scope commit messages with changelog classification and Developer Certificate of Origin sign-off. Attach ticket and milestone metadata for ticket-driven work. Use non-fast-forward merge commits for integration.

## Rationale

A consistent subject makes history searchable. The changelog classification and paired breaking-change markers make release impact explicit. Ticket and milestone references connect each change to planned work, and merge commits preserve how reviewed changes entered the target branch.

## Consequences

Contributors must prepare atomic commits and supply accurate metadata. Merge commits add history entries and require the same sign-off checks as other commits. Authorized scaffolding can proceed while ticket and milestone infrastructure is unavailable.

## References

- [STD-0001](../standards/STD-0001-commit-convention.md), commit rules.
- [STD-0003](../standards/STD-0003-label-convention.md), shared scope vocabulary.
- [STD-0004](../standards/STD-0004-milestone-convention.md), milestone identifiers.
- [Git commit](https://git-scm.com/docs/git-commit), sign-off behavior.
- [Git merge](https://git-scm.com/docs/git-merge) and [GitHub pull request merges](https://docs.github.com/en/pull-requests/reference/pull-request-merges), merge behavior.
- [Developer Certificate of Origin](https://developercertificate.org/).
