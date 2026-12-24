# ADR-0006: Issue Convention

| Metadata | Value |
|---|---|
| Status | Accepted |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-23 |
| Updated At | 2026-12-23 |

## Context

Pouch uses GitHub issues to collect public feedback and track authorized implementation.

## Decision Drivers

Keep public intake accessible, protect vulnerability reports, and make implementation authorization and acceptance criterions traceable.

## Considered Alternatives

- One form for all issues minimizes template maintenance and asks reporters for details they may lack.
- Converting reports directly into implementation tickets preserves a single thread but makes authorization and scope harder to distinguish from the original request.
- Separate public forms and implementation tickets allow multiple reports to inform one reviewed plan, with links to maintain.

## Decision

Collect public reports with type-specific forms and route vulnerabilities to private reporting. The `plan` skill creates separate implementation tickets, derives identifiers from their assigned GitHub issue numbers, and records independent review and owner authorization before marking them ready.

## Rationale

Reporters can describe what they observe or need. Maintainers can agree on outcomes, constraints, and ordered implementation steps while leaving choices open within the authorized scope.

## Consequences

Maintainers link reports to the work they inform and verify each report’s resolution separately from successful ticket integration.

## References

- [STD-0006](../standards/STD-0006-issue-convention.md), issue rules and templates.
- [STD-0003](../standards/STD-0003-label-convention.md), labels and workflow states.
- [STD-0004](../standards/STD-0004-milestone-convention.md), milestone assignments.
