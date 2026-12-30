# Database testing

Run from the repository root on Linux, WSL, native Windows, or macOS. Use Docker Engine 28.0 or newer with a Compose release that supports `up --wait`, and the native `sqlite3` CLI 3.37.2 or newer. Use a local daemon with default bridge routing so the published endpoints reach the host's loopback interface. [Docker port publishing](https://docs.docker.com/engine/network/port-publishing/)

- **Linux** can use Docker Engine or Docker Desktop.
- **WSL2** can use Docker Desktop with integration enabled for the distro running `cargo xtask`. Keep the checkout and temporary files on the Linux filesystem. WSL1 requires a separately configured Docker client connection and access to the daemon's loopback publications. Docker Desktop's distro integration uses WSL2. [Docker Desktop WSL integration](https://docs.docker.com/desktop/features/wsl/)
- **Native Windows and macOS** can use Docker Desktop. Select Linux containers on Windows. Run the native Docker and SQLite clients from the same host as Cargo. [Docker Desktop for Windows](https://docs.docker.com/desktop/setup/install/windows-install/) · [Docker Desktop for Mac](https://docs.docker.com/desktop/setup/install/mac-install/)

## Install the SQLite CLI

If `sqlite3` is missing, use the instructions for the environment that runs `cargo xtask`. In WSL, install the Linux package inside the distro.

| Platform | Installation | Package |
| --- | --- | --- |
| Ubuntu or Debian | `sudo apt update && sudo apt install sqlite3` | [Ubuntu](https://packages.ubuntu.com/sqlite3) · [Debian](https://packages.debian.org/stable/sqlite3) |
| Fedora | `sudo dnf install sqlite` | [Fedora](https://packages.fedoraproject.org/pkgs/sqlite/sqlite/) |
| Arch Linux | `sudo pacman -S sqlite` | [Arch Linux](https://archlinux.org/packages/core/x86_64/sqlite/) |
| macOS | Use the system CLI if it meets the minimum, or run `brew install sqlite` and add the installed formula's `bin` directory to your shell's `PATH`. | [Homebrew](https://formulae.brew.sh/formula/sqlite) |
| Native Windows | Extract `sqlite3.exe` from the Windows command-line tools archive for your architecture and add its directory to your user `Path`. Open a new terminal. | [SQLite downloads](https://www.sqlite.org/download.html) |

Run `sqlite3 --version` in the same shell and confirm it reports 3.37.2 or newer. Then run `cargo xtask db-test`.

## Run the smoke tests

```sh
docker compose -f .docker/compose.yml config --quiet
docker compose -f .docker/compose.yml pull
sqlite3 --version
cargo xtask db-smoke
cargo xtask db-test
cargo xtask ci
```

The smoke runner starts both services in a uniquely named Compose project and waits for authenticated TCP healthchecks. It confirms the published loopback endpoints are reachable and verifies credentials using each image's SQL client. It loads the shared fixture into fresh PostgreSQL case databases and exercises PostgreSQL row policies using case-specific application roles. The MySQL smoke verifies service readiness and authentication. The SQLite smoke uses a separate in-memory connection and a temporary WAL-mode file that a second process can read. These checks establish infrastructure behavior using database tooling. Product behavior requires the corresponding Pouch driver suites.

The lifecycle suite also exercises repeated and overlapping projects, parallel PostgreSQL cases, interruption, and failed-run recovery. It starts its own environments. The database suite is an explicit invocation and fails if Docker, the native SQLite CLI, or the environment is unusable. Workspace quality gates retain their existing `xtask` entry points.

## Inspect or start an environment manually

Use a fresh project name for each disposable environment. The manual defaults are PostgreSQL at `127.0.0.1:15432` and MySQL at `127.0.0.1:13306`. Override them with `POUCH_POSTGRESQL_PORT` and `POUCH_MYSQL_PORT`, or set each to `0` for Docker-assigned ports. Automated runs allocate their ports dynamically.

```text
docker compose -p pouch-inspect -f .docker/compose.yml up --wait --wait-timeout 120
docker compose -p pouch-inspect -f .docker/compose.yml ps
docker compose -p pouch-inspect -f .docker/compose.yml port postgresql 5432
docker compose -p pouch-inspect -f .docker/compose.yml port mysql 3306
docker compose -p pouch-inspect -f .docker/compose.yml logs --tail 30 postgresql mysql
```

Both bootstrap databases are named `pouch_test`. The Compose file contains disposable test credentials. To validate authenticated TCP directly inside each service, run these queries and expect `1` from each.

```text
docker compose -p pouch-inspect -f .docker/compose.yml exec -T -e PGPASSWORD=pouch_test postgresql psql -X -w -h 127.0.0.1 -U pouch -d pouch_test -c "SELECT 1"
docker compose -p pouch-inspect -f .docker/compose.yml exec -T -e MYSQL_PWD=pouch_test mysql mysql --protocol=TCP --host=127.0.0.1 --user=pouch --database=pouch_test --execute="SELECT 1"
docker compose -p pouch-inspect -f .docker/compose.yml down --volumes --timeout 3
```

Run the same `down` command if manual startup fails. The automated runner tears down its project on success, failure, Ctrl+C, and Unix SIGTERM. If interrupted before it can finish, copy the recovery directory printed at startup and retry cleanup from the same checkout and Docker daemon.

```text
cargo xtask db-cleanup "<printed run directory>"
```

Replace the quoted text with the printed path. Cleanup checks the adjacent ownership marker and refuses a live run or an in-flight Compose operation. Keep the marker until cleanup finishes. Once that run has been removed, repeating cleanup has no effect.

Use a private temporary directory on the host filesystem. Set `TMPDIR` on Linux or macOS, or `TEMP` on Windows, to an existing private directory when the default temporary storage may be cleared before recovery.

## Add a fixture or case

Keep deterministic synthetic seed data in versioned SQL recipes under [fixtures](fixtures). Keep PostgreSQL policies and role grants in a PostgreSQL-specific recipe. Set up fresh fixture state before assertions. Allow cases to commit and open multiple connections within their own database.

The PostgreSQL administrative role provisions databases and policies and reads back protected state after assertions. Open application connections with the case's non-owner, non-superuser role without `BYPASSRLS`. Revoke public connect privileges and grant each application role access to its own case database. Close case clients before dropping databases and roles. PostgreSQL 18.7 uses SCRAM for host authentication. MySQL is pinned to 8.4.13.1. Both images use tmpfs data storage and a project-local bridge network.

Open a new `sqlite3 :memory:` session for each connection-local fixture. Use a case-owned SQLite file for persistence or multiple connections. Close any extra clients before leaving the fixture context so cleanup can remove the private directory, database, and any WAL and shared-memory sidecars. The file fixture uses WAL mode and each invocation creates its own file. SQLite runs locally and requires no Compose service.
