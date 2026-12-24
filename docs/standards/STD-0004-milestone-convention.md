# STD-0004: Milestone Convention

| Metadata | Value |
|---|---|
| Status | Active |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-23 |
| Updated At | 2026-12-24 |

## Overview

Defines how GitHub milestones are named, assigned, and closed against Pouch roadmaps.

## Goals

Keep implementation work traceable to a single roadmap outcome and close milestones only when that outcome is verified.

## Non-Goals

Roadmap planning, issue formats, and release scheduling.

## Scope

Pouch GitHub milestones and their assignment to implementation tickets and public reports.

## Terminology

A roadmap milestone is an entry with a local identifier, deliverables, and acceptance criterions as defined by the roadmap template. A GitHub milestone groups tracked work for that entry.

## Standards

- Each GitHub milestone MUST correspond to exactly one existing roadmap milestone. Maintainers MUST NOT create multiple GitHub milestones for the same roadmap milestone.
- The GitHub milestone title MUST follow `<roadmap-id>:<milestone-id>`, using the roadmap identifier and its local milestone identifier, as in `ROADMAP-0001:M01`.
- The description MUST include the roadmap milestone title and a reference to its entry in the roadmap.
- Each implementation ticket MUST be assigned exactly one GitHub milestone.
- A due date MAY be set and MUST reflect a confirmed date when present.
- Use the [roadmap milestone lifecycle](../roadmaps/README.md#milestone-lifecycle). Reconcile the roadmap with the GitHub milestone assignment and verified ticket evidence. Record issue references and completion status, update roadmap metadata and its index, and persist these changes in dedicated commits before merging.
- Maintainers MUST close the GitHub milestone only after successful integration confirms all associated tickets are integrated and all required deliverables and acceptance criterions are satisfied. Maintainers MUST NOT fabricate roadmap references or completion status.

## Exceptions

Public reports MAY remain unassigned.

## Enforcement

Verify the title and description against the roadmap when creating or editing a milestone, and check assignments on implementation tickets. Before closure, check evidence for each required deliverable and acceptance criterion. Keep a milestone open while any requirement remains unmet.

## References

- [ADR-0004](../decisions/ADR-0004-milestone-convention.md), governing decision.
- [Roadmap template](../templates/ROADMAP.md), milestone structure.
- [STD-0001](STD-0001-commit-convention.md), commit milestone metadata.
- [STD-0003](STD-0003-label-convention.md), report and implementation labels.
- [GitHub milestone creation and editing](https://docs.github.com/en/issues/using-labels-and-milestones-to-track-work/creating-and-editing-milestones-for-issues-and-pull-requests).
