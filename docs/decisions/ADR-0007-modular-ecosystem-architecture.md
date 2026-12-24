# ADR-0007: Modular Ecosystem Architecture

| Metadata | Value |
|---|---|
| Status | Accepted |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-24 |
| Updated At | 2026-12-24 |

## Context

Pouch serves consumers that need a single database capability and applications that want a unified entry point. PRD-0001 describes both standalone adoption and composition in UC-01 through UC-03.

## Decision Drivers

PRD-0001 FR-003, NFR-001, and C-04 require composition, independent crate consumption, and distinct ownership for workflow orchestration.

## Considered Alternatives

- A monolithic crate with feature flags would simplify distribution but would place capability boundaries within one package.
- Fully isolated crates with no cohesive entry point would support standalone adoption but leave ecosystem composition to each application.

## Decision

Organize the ecosystem as independently consumable crates with focused responsibilities. Keep dependency directions acyclic and let capability crates depend on the shared contracts and capabilities they actually need. The unified `pouch` crate composes ecosystem capabilities. The `pouch-workflow` crate owns workflow orchestration and remains independently consumable. Capability crates must not depend on the unified entry point.

## Rationale

This structure lets an application choose a capability without adopting unrelated tooling or the unified entry point. It gives consumers a composed path while keeping responsibility for orchestration in one crate.

## Consequences

The ecosystem architecture will map the planned roster to responsibilities and allowed dependency directions. Product validation will exercise separate query-only and migration-only consumers and a unified consumer. Maintaining separate crates requires explicit shared contracts and dependency-graph checks.

## References

- [PRD-0001 Pouch Ecosystem Requirements](../requirements/PRD-0001-pouch-ecosystem-requirements.md)
- [ROADMAP-0001 M02 System Architecture](../roadmaps/ROADMAP-0001-project-foundation.md#m02-system-architecture)
