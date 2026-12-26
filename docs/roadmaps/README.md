# Roadmaps

## Overview

Delivery outcomes, milestones, dependencies, and progress.

## Convention

- Identifier `ROADMAP-XXXX`
- Filename `ROADMAP-XXXX-lower-kebab-case.md`
- Statuses Proposed, Active, Completed, Archived
- Template [ROADMAP.md](../templates/ROADMAP.md)

Follow the [common conventions](../README.md#convention) when adding or updating entries.

## Milestone lifecycle

Milestone statuses are separate from roadmap document statuses. Use exactly these values.

- Pending for every milestone at roadmap creation.
- In Progress when implementation of the first associated ticket begins.
- Completed when all associated tickets are successfully integrated and all milestone acceptance criterions are satisfied.

Prepare Completed on the branch that integrates the final outstanding ticket only once all other completion conditions have been verified for that merge. Completion takes effect when the qualifying merge succeeds. Verify completion before closing the GitHub milestone.

Record changes under [STD-0004](../standards/STD-0004-milestone-convention.md).

## Index

| ID           | Title                                                    | Status | Updated At |
| ------------ | -------------------------------------------------------- | ------ | ---------- |
| ROADMAP-0001 | [Project Foundation](ROADMAP-0001-project-foundation.md) | Active | 2026-12-26 |
