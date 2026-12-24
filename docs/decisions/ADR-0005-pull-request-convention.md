# ADR-0005: Pull Request Convention

| Metadata | Value |
|---|---|
| Status | Accepted |
| Supersedes | None |
| Superseded By | None |
| Created At | 2026-12-23 |
| Updated At | 2026-12-23 |

## Context

Pouch needs pull requests to carry the evidence reviewers need to check authorized work and integrate it through the approved branch and commit conventions.

## Decision Drivers

Trace implementation to one ticket, make review evidence consistent, and preserve the owner’s integration authority.

## Considered Alternatives

- Free-form descriptions give authors flexibility and make reviewers search for missing evidence.
- A single checklist gives reviewers a common baseline but cannot prompt for evidence specific to each type of work.
- Type-specific templates with shared sections provide a common review structure and targeted checks, with five templates to maintain.

## Decision

Use ticket-prefixed titles with the approved commit vocabulary. Use five templates selected by work type. Implementation pull requests inherit applicable labels and the milestone from one authorized ticket. Keep final integration review and owner approval in `integrate`, and use the established branch routing and merge convention.

## Rationale

The ticket carries the authorization and expected outcomes. A consistent description exposes validation and release impact, while type-specific checks capture the evidence most relevant to the change.

## Consequences

Authors prepare evidence before delivery. Integrators independently verify it, obtain owner approval, and synchronize ticket state after integration. Cleanup removes successfully merged implementation branches.

## References

- [STD-0005](../standards/STD-0005-pull-request-convention.md), pull request rules and templates.
- [STD-0001](../standards/STD-0001-commit-convention.md), commit and merge rules.
- [STD-0002](../standards/STD-0002-branch-convention.md), branch routing.
