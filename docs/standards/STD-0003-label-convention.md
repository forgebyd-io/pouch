# STD-0003: Label Convention

| Metadata | Value |
|---|---|
| Status | Active |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-23 |
| Updated At | 2026-12-24 |

## Overview

Defines the GitHub label vocabulary, colors, assignment rules, and status transitions for Pouch.

## Goals

Support consistent filtering, public intake, and work tracking.

## Non-Goals

Issue formats and pull request conventions.

## Scope

The Pouch GitHub label catalog and labels on public reports, implementation tickets, and pull requests.

## Terminology

Priority measures urgency. Severity measures impact independently of priority.

## Standards

Categorized labels MUST use `<category>:<value>` with the values, casing, and six-digit hex colors below.

| Category | Values | Color |
|---|---|---|
| `kind` | `report`, `implementation` | `6366F1` |
| `type` | `documentation`, `feature`, `maintenance`, `bug`, `performance` | `2563EB` |
| `scope` | `repository`, `workspace`, `dependencies`, `pouch`, `cli`, `core`, `codegen`, `derive`, `pgsql`, `mysql`, `sqlite`, `pool`, `orm`, `query`, `mock`, `migrate`, `introspect`, `telemetry`, `workflow` | `64748B` |

| Category | Value | Color |
|---|---|---|
| `status` | `needs-triage` | `D97706` |
| `status` | `open` | `94A3B8` |
| `status` | `ready` | `0D9488` |
| `status` | `in-progress` | `2563EB` |
| `status` | `in-review` | `9333EA` |
| `status` | `ready-to-merge` | `65A30D` |
| `status` | `merged` | `15803D` |
| `status` | `blocked` | `DC2626` |
| `priority` | `P0` | `B91C1C` |
| `priority` | `P1` | `EA580C` |
| `priority` | `P2` | `CA8A04` |
| `priority` | `P3` | `64748B` |
| `severity` | `critical` | `B91C1C` |
| `severity` | `high` | `EA580C` |
| `severity` | `medium` | `CA8A04` |
| `severity` | `low` | `64748B` |

- Each report and implementation ticket MUST have exactly one `kind`, one `type`, and one `status`. Each pull request MUST have exactly one `status`. Each implementation ticket MUST have one or more `scope` labels and exactly one `priority`.
- Priority MUST reflect urgency. `P0` is critical, `P1` is high, `P2` is normal, and `P3` is low. The default implementation priority MUST be `P2`.
- A report or ticket MAY carry one `severity` based on impact.
- Status changes MUST replace the existing status label. Public intake progresses from `needs-triage` → `open`. Implementation progresses from `open` → `ready` → `in-progress` → `in-review` → `ready-to-merge` → `merged`.
- An implementation issue and its PR MUST carry the same single status label once the PR exists. Replace status labels while preserving other labels. Verify both results and reconcile any partial or uncertain update before advancing.
- Review discussions and requested revisions MUST use `status:in-review`. Use `status:ready-to-merge` only with explicit PR approval for the current revision and satisfaction of applicable gates. If approval becomes stale, dismissed, or otherwise invalid, return both items to `status:in-review` and renew affected review and validation. Use `status:merged` only after successful integration.
- When moving active work to `status:blocked`, record the cause, prior status, and current issue lifecycle. `integrate` MUST apply it to both items on a blocking failure before a confirmed merge. Preserve the issue lifecycle. After resolution, restore the prior status if its gates still hold, or resume in `status:in-review` when PR approval was invalidated. Reconcile any already-completed merge before restoring a pre-merge state.
- When configuring remote labels, maintainers MUST retain `good first issue` and `help wanted` and remove all other built-in GitHub labels.

## Exceptions

Public reports MAY omit scope and priority during triage. The retained built-in labels use their original names.

## Enforcement

Check names and colors against the catalog when configuring remote labels. Check cardinality when labeling items and verify transitions before changing status. Correct invalid labels and assignments when found.

## References

- [ADR-0003](../decisions/ADR-0003-label-convention.md), governing decision.
- [STD-0001](STD-0001-commit-convention.md), commit scopes.
- [STD-0002](STD-0002-branch-convention.md), branch types.
- [STD-0004](STD-0004-milestone-convention.md), implementation milestone assignments.
