# ADR-0019: Workflow Orchestration Architecture

| Metadata | Value |
|---|---|
| Status | Proposed |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-26 |
| Updated At | 2026-12-26 |

## Context

The unified entry point brings database capabilities together. Some consumers may also want to coordinate multiple operations as a workflow.

## Decision Drivers

PRD-0001 FR-003 and C-04 distinguish unified composition from workflow orchestration. NFR-001 and NFR-002 preserve independent consumption and the application role boundary. General-purpose workflow orchestration is deferred beyond the MVP.

## Considered Alternatives

- Putting orchestration in `pouch` would centralize composed workflows but require standalone workflow users to adopt the unified entry point.
- Making database capabilities responsible for their own cross-capability orchestration would distribute coordination and invite dependency cycles.

## Decision

`pouch` owns the unified entry point and capability composition. `pouch-workflow` owns coordination of multi-step workflows, including step ordering and reporting workflow outcomes. Workflow depends only on the shared contracts and capabilities it uses. Capability crates and workflow remain independently consumable without depending on `pouch`. The MVP composition of query execution and migration can be used independently of workflow orchestration.

Each participating component retains its operational responsibilities and access boundary. Workflow coordination preserves policy-subject application execution and distinct schema administration access, including when the steps target the same database. The component performing an operation retains ownership of its outcome. Workflow adds context about step and workflow outcomes.

## Rationale

Distinct composition and coordination boundaries support standalone workflow adoption and let the unified entry point compose database capabilities without expanding their dependency graphs.

## Consequences

The workflow roadmap will define orchestration APIs and execution semantics, including failure handling and transaction boundaries. Composed and standalone workflows will need evidence that each step uses the intended access path.

## References

- [PRD-0001 Pouch Ecosystem Requirements](../requirements/PRD-0001-pouch-ecosystem-requirements.md)
- [ROADMAP-0001 M02 System Architecture](../roadmaps/ROADMAP-0001-project-foundation.md#m02-system-architecture)
- [ADR-0007](ADR-0007-modular-ecosystem-architecture.md)
- [ADR-0009](ADR-0009-dependency-management.md)
- [ADR-0010](ADR-0010-rls-first-architecture.md)
- [ADR-0012](ADR-0012-async-runtime-strategy.md)
- [ADR-0015](ADR-0015-schema-management-architecture.md)
- [ADR-0020](ADR-0020-error-handling-architecture.md)
