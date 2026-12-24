# ADR-0003: Label Convention

| Metadata | Value |
|---|---|
| Status | Accepted |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-23 |
| Updated At | 2026-12-23 |

## Context

GitHub labels need to distinguish the kind, type, affected scope, workflow state, urgency, and impact of Pouch work.

## Decision Drivers

Keep filtering consistent, support incomplete public intake, and share the vocabulary used in branch names and commit subjects.

## Considered Alternatives

- Built-in labels are available immediately but cover only part of the needed classification.
- Free-form labels allow quick additions but make filtering and consistency checks harder.
- Category-prefixed labels provide predictable filters and explicit cardinality, with a catalog to maintain.

## Decision

Adopt category-prefixed labels with fixed values and colors, preserve the approved status transitions, and retain the two built-in contributor-discovery labels.

## Rationale

Independent fields let maintainers distinguish urgency from impact and affected areas from work type. A single status makes workflow state clear. Public triage can begin before scope and priority are known.

## Consequences

Maintainers must check required label counts and replace the status label as work advances. When the catalog is configured, some built-in labels will be removed. GitHub removes a deleted label from existing items carrying it.

## References

- [STD-0003](../standards/STD-0003-label-convention.md), label catalog and rules.
- [STD-0001](../standards/STD-0001-commit-convention.md), consumers of scope values.
- [STD-0002](../standards/STD-0002-branch-convention.md), consumers of type values.
- [GitHub label management](https://docs.github.com/en/issues/using-labels-and-milestones-to-track-work/managing-labels).
