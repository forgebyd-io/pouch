# ADR-0004: Milestone Convention

| Metadata | Value |
|---|---|
| Status | Accepted |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-23 |
| Updated At | 2026-12-23 |

## Context

Pouch roadmaps define delivery outcomes. GitHub milestones group implementation work and need a stable link back to the roadmap.

## Decision Drivers

Keep assignments traceable, avoid speculative deadlines, and verify completion against the promised outcomes.

## Considered Alternatives

- Free-form milestone titles are readable but can drift from roadmap identifiers.
- Release or calendar buckets support scheduling but may mix work with different acceptance criterions.
- Roadmap-based identifiers make the mapping explicit and require a roadmap entry before a GitHub milestone can be created.

## Decision

Use one GitHub milestone per represented roadmap milestone, named with the roadmap and milestone identifiers. Assign exactly one milestone to each implementation ticket and use roadmap deliverables and acceptance criterions to determine closure.

## Rationale

The composite identifier distinguishes milestones with the same local identifier in different roadmaps. A single assignment gives each implementation ticket a clear delivery outcome. GitHub's progress percentage counts tracked items, while roadmap acceptance criterions determine whether the outcome is complete.

## Consequences

Maintainers must verify roadmap references and completion evidence when managing milestones. Public reports can enter triage without a delivery assignment, and dates can be left unset.

## References

- [STD-0004](../standards/STD-0004-milestone-convention.md), milestone rules.
- [STD-0001](../standards/STD-0001-commit-convention.md), commit milestone metadata.
- [Roadmap template](../templates/ROADMAP.md), milestone identifiers and acceptance criterions.
- [GitHub milestones](https://docs.github.com/en/issues/using-labels-and-milestones-to-track-work/about-milestones).
