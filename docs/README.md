# Pouch Documentation

## Overview

This directory contains Pouch’s authoritative project documentation.

## Convention

### Documents

- Write in Markdown. Allocate identifiers in the form `<TYPE>-XXXX`, sequentially from `0001` for each document type.
- Name each file `<TYPE>-XXXX-lower-kebab-case.md` and begin it with `# <TYPE>-XXXX: <Title>`.
- Use relative Markdown links for document references. Preserve the template’s section names, spelling, and order. Mark inapplicable sections as `Not applicable`.

### Metadata

- Place the metadata table immediately after the title and use the statuses listed in the category index. New documents start as `Proposed`.
- Use `YYYY-MM-DD` dates. Set `Created At` when creating the document and keep it immutable. Update `Updated At` whenever the document changes.
- Use `None` for `Supersedes` and `Superseded By` until they apply. When one document supersedes another, update both documents with explicit relative links labeled by document identifier.

### Indexes

- Sort category entries by identifier, link each title to its document, and synchronize each row with the document title and metadata.
- Retain superseded and deprecated documents in the index. Use a single row of em dashes when the category is empty.

## Index

| Directory                                | Purpose                                                             |
| ---------------------------------------- | ------------------------------------------------------------------- |
| [Architectures](architectures/README.md) | System designs, component boundaries, interfaces, and data flows.   |
| [Decisions](decisions/README.md)         | Architectural decisions, alternatives, rationale, and consequences. |
| [Requirements](requirements/README.md)   | Product requirements, goals, and acceptance criterions.             |
| [Standards](standards/README.md)         | Project conventions, rules, and enforcement.                        |
| [Roadmaps](roadmaps/README.md)           | Delivery outcomes, milestones, dependencies, and progress.          |
| [Guides](guides/README.md)               | Procedural and usage guidance for Pouch.                            |
| [Templates](templates/README.md)         | Canonical starting points for project documents.                    |
