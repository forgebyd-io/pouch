<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg">
    <img src="assets/logo-light.svg" alt="Pouch" width="320">
  </picture>
</p>

<p align="center">
  <strong>
    Everything you need for database in Rust, <br>
    in small crates you can use alone or together.
  </strong>
</p>

<p align="center">
  <em>
    Independent by design, whole by choice. <br>
    Carry only what you need.
  </em>
</p>

## Overview

Pouch is a composable Rust database ecosystem. It aims to let applications use individual crates for tasks such as querying or schema migrations, or combine them as their needs grow.

## Design Principles

- **Independent crates.** Keep each crate usable on its own and composable with the rest of the ecosystem.
- **Row-level security first.** Treat database-enforced row access policies as a design requirement.
- **PostgreSQL first.** Start with PostgreSQL and keep database-specific behavior in the corresponding crates.
- **Tokio first.** Design asynchronous database operations around Tokio.

## Ecosystem

The workspace contains the 16 crate foundations below. The [ecosystem architecture](docs/architectures/ARCH-0001-pouch-ecosystem-architecture.md#component-responsibilities) defines their boundaries and dependency directions.

| Crate              | Intended responsibility                                             |
| ------------------ | ------------------------------------------------------------------- |
| `pouch`            | Provide a unified entry point and orchestrate ecosystem crates.     |
| `pouch-core`       | Define shared database interfaces and types.                        |
| `pouch-pgsql`      | Provide PostgreSQL connectivity and database-specific behavior.     |
| `pouch-mysql`      | Provide MySQL connectivity and database-specific behavior.          |
| `pouch-sqlite`     | Provide SQLite connectivity and database-specific behavior.         |
| `pouch-pool`       | Manage reusable database connections.                               |
| `pouch-query`      | Build SQL queries.                                                  |
| `pouch-orm`        | Map Rust models to database records.                                |
| `pouch-derive`     | Provide derive macros for database types and models.                |
| `pouch-codegen`    | Generate Rust code from database definitions.                       |
| `pouch-migrate`    | Apply and track schema migrations.                                  |
| `pouch-introspect` | Inspect database schemas and metadata.                              |
| `pouch-mock`       | Provide database test doubles.                                      |
| `pouch-telemetry`  | Instrument database operations.                                     |
| `pouch-cli`        | Expose database development tasks through a command-line interface. |
| `pouch-workflow`   | Provide workflow orchestration.                                     |

## Project Status

The workspace provides dependency-free crate foundations. The responsibilities in the table describe planned capabilities.

Build the workspace or check an individual crate from the repository root:

```sh
cargo build --locked --workspace
cargo check --locked -p pouch-core
```

The repository pins Rust 1.101.0 for development. The crates target Rust 1.85.0 or later.

## Documentation

Start with the [documentation index](docs/README.md) for the project’s [accepted decisions](docs/decisions/README.md) and [active standards](docs/standards/README.md).

## Roadmap

The [Project Foundation roadmap](docs/roadmaps/ROADMAP-0001-project-foundation.md) covers the initial architecture, engineering standards, and workspace foundations. See the [roadmap index](docs/roadmaps/README.md) for delivery plans and milestone progress.

## Contributing

See the [contribution guide](CONTRIBUTING.md) for the development workflow and the [Code of Conduct](CODE_OF_CONDUCT.md) for community expectations.

## Security

Report suspected vulnerabilities privately using the [security policy](SECURITY.md).

## License

Except where otherwise indicated, Pouch is available under the [MIT License](LICENSE-MIT) or the [Apache License, Version 2.0](LICENSE-APACHE), at your option (`MIT OR Apache-2.0`).
