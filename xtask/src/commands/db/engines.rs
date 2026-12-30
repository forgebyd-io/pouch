use std::{
    ffi::OsStr,
    fs,
    io::{BufRead, BufReader, Write},
    path::PathBuf,
    process::{Command, Output, Stdio},
    sync::mpsc,
    thread,
    time::Duration,
};

use super::{
    DbResult,
    compose::{Run, nonce},
    expect,
    process::{Process, captured, checked},
    with_cleanup,
};

const FIXTURE: &str = include_str!("../../../../.docker/fixtures/smoke-v1.sql");
const POSTGRESQL_RLS: &str = include_str!("../../../../.docker/fixtures/postgresql-rls-v1.sql");
const ADMIN: &str = "pouch";
const PASSWORD: &str = "pouch_test";
const WRONG_PASSWORD: &str = "invalid-test-password";
const MAINTENANCE_DATABASE: &str = "postgres"; // PostgreSQL's built-in maintenance database.
const CASES: [(&str, &str); 2] = [("smoke_a", "smoke_a_app"), ("smoke_b", "smoke_b_app")];

fn postgresql_client(
    run: &Run,
    sql: &str,
    (database, user, password): (&str, &str, &str),
    case_role: Option<&str>,
    cancellable: bool,
) -> DbResult<Output> {
    let mut command = run.command()?;
    command.args([
        "exec",
        "-T",
        "-e",
        "PGCONNECT_TIMEOUT=5",
        "-e",
        "PGOPTIONS=-c statement_timeout=10000",
        "postgresql",
        "sh",
        "-ec",
        r#"IFS= read -r PGPASSWORD; export PGPASSWORD; exec psql "$@""#,
        "psql",
        "-X",
        "-w",
        "-qAt",
        "-v",
        "ON_ERROR_STOP=1",
        "-v",
        "VERBOSITY=verbose",
        "-h",
        "127.0.0.1",
        "-U",
        user,
        "-d",
        database,
    ]);
    if let Some(role) = case_role {
        command.args(["-v", &format!("case_role={role}")]);
    }
    captured(
        &mut command,
        "PostgreSQL TCP query",
        &format!("{password}\n{sql}\n"),
        25,
        cancellable,
    )
}

fn admin(run: &Run, sql: &str, cancellable: bool, redact: &[&str]) -> DbResult<String> {
    checked(
        postgresql_client(
            run,
            sql,
            (MAINTENANCE_DATABASE, ADMIN, PASSWORD),
            None,
            cancellable,
        )?,
        "PostgreSQL administrative query",
        redact,
    )
}

fn rejected(output: &Output, marker: &str, context: &str) -> DbResult {
    if output.status.success() || !String::from_utf8_lossy(&output.stderr).contains(marker) {
        return Err(format!(
            "{context}: expected rejection ({marker}), got {}",
            output.status
        ));
    }
    Ok(())
}

pub(super) fn postgresql(run: &Run, after_first_case: impl FnOnce() -> DbResult) -> DbResult {
    let version = admin(run, "SHOW server_version;", true, &[])?;
    let invalid = postgresql_client(
        run,
        "SELECT 1;",
        (MAINTENANCE_DATABASE, ADMIN, WRONG_PASSWORD),
        None,
        true,
    )?;
    rejected(
        &invalid,
        "password authentication failed",
        "PostgreSQL TCP password",
    )?;
    admin(
        run,
        "REVOKE CONNECT ON DATABASE postgres, pouch_test, template1 FROM PUBLIC;",
        true,
        &[],
    )?;
    let first_password = nonce()?;
    let second_password = nonce()?;
    let mut count = 0;
    let result = (|| {
        count += 1;
        provision_case(run, CASES[0], &first_password)?;
        after_first_case()?;
        count += 1;
        provision_case(run, CASES[1], &second_password)?;
        thread::scope(|scope| {
            let first = scope.spawn(|| check_case(run, CASES[0], CASES[1].0, &first_password));
            let second = check_case(run, CASES[1], CASES[0].0, &second_password);
            first.join().expect("PostgreSQL fixture case").and(second)
        })
    })();
    let mut cleanup_error = None;
    for (database, role) in CASES[..count].iter().rev() {
        if let Err(error) = admin(
            run,
            &format!("DROP DATABASE IF EXISTS {database};\nDROP ROLE IF EXISTS {role};"),
            false,
            &[],
        ) {
            cleanup_error = Some(match cleanup_error {
                Some(previous) => format!("{previous}\n{error}"),
                None => error,
            });
        }
    }
    with_cleanup(
        result,
        cleanup_error.map_or(Ok(()), Err),
        "PostgreSQL case cleanup",
    )?;
    println!(
        "{}: PostgreSQL {version} authenticated fixture and RLS smoke passed",
        run.project()
    );
    Ok(())
}

fn provision_case(run: &Run, (database, role): (&str, &str), password: &str) -> DbResult {
    admin(
        run,
        &format!(
            "CREATE ROLE {role} LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOINHERIT \
         NOREPLICATION NOBYPASSRLS PASSWORD '{password}';\n\
         CREATE DATABASE {database};\n\
         REVOKE CONNECT ON DATABASE {database} FROM PUBLIC;\n\
         GRANT CONNECT ON DATABASE {database} TO {role};"
        ),
        true,
        &[password],
    )?;
    checked(
        postgresql_client(
            run,
            &format!("{FIXTURE}{POSTGRESQL_RLS}"),
            (database, ADMIN, PASSWORD),
            Some(role),
            true,
        )?,
        "seed PostgreSQL fixture",
        &[],
    )?;
    Ok(())
}

fn check_case(run: &Run, (database, role): (&str, &str), peer: &str, password: &str) -> DbResult {
    let marker = format!("{}_{database}", &run.project()[run.project().len() - 16..]);
    let query = |sql| postgresql_client(run, sql, (database, role, password), None, true);
    let foreign = postgresql_client(run, "SELECT 1;", (peer, role, password), None, true)?;
    rejected(
        &foreign,
        "permission denied for database",
        "PostgreSQL cross-case connection",
    )?;
    let read_write = format!(
        "SELECT current_user, row_security_active('smoke_item'), NOT rolsuper, NOT rolbypassrls,\n\
         NOT pg_has_role(current_user, 'pouch', 'MEMBER'),\n\
         NOT EXISTS (SELECT 1 FROM pg_class WHERE oid = 'smoke_item'::regclass AND relowner = pg_roles.oid)\n\
         FROM pg_roles WHERE rolname = current_user;\n\
         SELECT count(*) FROM smoke_item;\n\
         SET pouch.tenant = 'tenant_a';\n\
         SELECT string_agg(id::text, ',' ORDER BY id) FROM smoke_item;\n\
         UPDATE smoke_item SET tenant = 'tenant_a' WHERE id = 2 RETURNING id;\n\
         INSERT INTO smoke_item VALUES (3, 'tenant_a') RETURNING id;\n\
         INSERT INTO case_marker VALUES ('{marker}');\n\
         SELECT value FROM case_marker;"
    );
    let actual = checked(query(&read_write)?, "PostgreSQL case query", &[password])?;
    expect(
        &actual,
        &format!("{role}|t|t|t|t|t\n0\n1\n3\n{marker}"),
        database,
    )?;
    let denied =
        query("SET pouch.tenant = 'tenant_a'; INSERT INTO smoke_item VALUES (4, 'tenant_b');")?;
    rejected(&denied, "42501", "PostgreSQL cross-tenant insert")?;
    rejected(
        &denied,
        "row-level security",
        "PostgreSQL cross-tenant insert",
    )?;
    let observed = checked(
        postgresql_client(
            run,
            "SELECT id, tenant FROM smoke_item ORDER BY id; SELECT value FROM case_marker;",
            (database, ADMIN, PASSWORD),
            None,
            true,
        )?,
        "PostgreSQL authorized readback",
        &[],
    )?;
    expect(
        &observed,
        &format!("1|tenant_a\n2|tenant_b\n3|tenant_a\n{marker}"),
        database,
    )
}

#[cfg(test)]
pub(super) fn postgresql_cases_absent(run: &Run) -> DbResult {
    let observed = admin(
        run,
        "SELECT count(*) FROM pg_database WHERE datname IN ('smoke_a','smoke_b');\n\
         SELECT count(*) FROM pg_roles WHERE rolname IN ('smoke_a_app','smoke_b_app');",
        true,
        &[],
    )?;
    expect(&observed, "0\n0", "PostgreSQL case cleanup")
}

pub(super) fn mysql(run: &Run) -> DbResult {
    let query = |password: &str| {
        captured(
            run.command()?.args([
                "exec",
                "-T",
                "mysql",
                "sh",
                "-ec",
                r#"IFS= read -r MYSQL_PWD; export MYSQL_PWD; exec mysql "$@""#,
                "mysql",
                "--protocol=TCP",
                "--host=127.0.0.1",
                "--user=pouch",
                "--database=pouch_test",
                "--connect-timeout=5",
                "--batch",
                "--skip-column-names",
                "--execute=SELECT DATABASE(), VERSION_WITH_UPDATE()",
            ]),
            "MySQL TCP query",
            &format!("{password}\n"),
            25,
            true,
        )
    };
    let response = checked(query(PASSWORD)?, "MySQL TCP query", &[])?;
    let (database, version) = response
        .split_once('\t')
        .ok_or_else(|| format!("invalid MySQL version response: {response:?}"))?;
    expect(database, "pouch_test", "MySQL authenticated database")?;
    rejected(
        &query(WRONG_PASSWORD)?,
        "Access denied",
        "MySQL TCP password",
    )?;
    println!(
        "{}: MySQL {version} authenticated readiness smoke passed",
        run.project()
    );
    Ok(())
}

pub(super) fn sqlite_version() -> DbResult<String> {
    let action = "check native sqlite3 CLI (install sqlite3 >= 3.37.2)";
    let output = checked(
        captured(Command::new("sqlite3").arg("-version"), action, "", 5, true)?,
        action,
        &[],
    )?;
    let version = output.split_whitespace().next().unwrap_or_default();
    validate_sqlite_version(version)?;
    Ok(version.to_owned())
}

pub(super) fn validate_sqlite_version(version: &str) -> DbResult {
    let components: Vec<_> = version
        .split('.')
        .map(str::parse::<u32>)
        .collect::<Result<_, _>>()
        .map_err(|_| format!("invalid sqlite3 CLI version: {version:?}"))?;
    if !matches!(components.as_slice(), [major, minor, patch] if [*major, *minor, *patch] >= [3, 37, 2])
    {
        return Err(format!("sqlite3 >= 3.37.2 is required, found {version}"));
    }
    Ok(())
}

fn sqlite_command(run: &Run, database: &OsStr) -> Command {
    let mut command = Command::new("sqlite3");
    command
        .args(["-batch", "-bail", "-noheader", "-init"])
        .arg(run.empty_env())
        .arg(database);
    command
}

fn sqlite_query(run: &Run, database: &OsStr, sql: &str) -> DbResult<String> {
    let action = "SQLite CLI query";
    checked(
        captured(&mut sqlite_command(run, database), action, sql, 10, true)?,
        action,
        &[],
    )
}

pub(super) struct SqliteFile {
    pub(super) path: PathBuf,
    process: Process,
}

impl SqliteFile {
    pub(super) fn open(run: &Run) -> DbResult<Self> {
        let directory = run.directory.join(format!("sqlite-{}", nonce()?));
        fs::create_dir(&directory).map_err(|error| error.to_string())?;
        let path = directory.join("fixture.sqlite3");
        let action = "open SQLite WAL fixture";
        let mut process = Process::start(
            sqlite_command(run, path.as_os_str())
                .stdin(Stdio::piped())
                .stdout(Stdio::piped()),
            action,
        )?;
        let stdout = process
            .child()
            .stdout
            .take()
            .expect("SQLite stdout was piped");
        let (ready, response) = mpsc::sync_channel(1);
        thread::spawn(move || {
            let result = BufReader::new(stdout)
                .lines()
                .take(2)
                .collect::<std::io::Result<Vec<_>>>();
            let _ = ready.send(result);
        });
        write!(process.child().stdin.as_mut().expect("SQLite stdin was piped"),
            "PRAGMA journal_mode=WAL;\n{FIXTURE}INSERT INTO smoke_item VALUES (3, 'tenant_c');\n.print fixture-ready\n",
        ).map_err(|error| format!("{action}: {error}"))?;
        let lines = response
            .recv_timeout(Duration::from_secs(10))
            .map_err(|error| format!("{action}: {error}"))?
            .map_err(|error| format!("{action}: {error}"))?;
        expect(&lines.join("\n"), "wal\nfixture-ready", action)?;
        Ok(Self { path, process })
    }

    pub(super) fn check(&self, run: &Run) -> DbResult {
        for extension in ["sqlite3-wal", "sqlite3-shm"] {
            if !self.path.with_extension(extension).is_file() {
                return Err(format!("SQLite fixture missing {extension}"));
            }
        }
        expect(
            &sqlite_query(
                run,
                self.path.as_os_str(),
                "SELECT count(*) FROM smoke_item;",
            )?,
            "3",
            "SQLite second client reads committed WAL fixture",
        )
    }

    pub(super) fn finish(mut self, result: DbResult) -> DbResult {
        drop(self.process.child().stdin.take());
        let closed = self
            .process
            .wait("close SQLite fixture", Duration::from_secs(10), false);
        drop(self.process);
        let directory = self.path.parent().expect("fixture directory");
        let removed = fs::remove_dir_all(directory)
            .map_err(|error| format!("remove SQLite fixture: {error}"));
        let closed = closed.and_then(|status| {
            if status.success() {
                Ok(())
            } else {
                Err(format!("SQLite fixture exited with {status}"))
            }
        });
        let cleanup = with_cleanup(closed, removed, "SQLite fixture directory cleanup");
        with_cleanup(result, cleanup, "SQLite cleanup")
    }
}

pub(super) fn sqlite(run: &Run, version: &str) -> DbResult {
    let memory = OsStr::new(":memory:");
    expect(
        &sqlite_query(
            run,
            memory,
            &format!(
                "{FIXTURE}INSERT INTO smoke_item VALUES (3, 'tenant_c'); SELECT count(*) FROM smoke_item;"
            ),
        )?,
        "3",
        "SQLite in-memory fixture",
    )?;
    expect(
        &sqlite_query(
            run,
            memory,
            &format!("{FIXTURE}SELECT count(*) FROM smoke_item;"),
        )?,
        "2",
        "SQLite independent in-memory fixture",
    )?;
    let file = SqliteFile::open(run)?;
    let result = file.check(run);
    file.finish(result)?;
    println!("{}: SQLite {version} fixture smoke passed", run.project());
    Ok(())
}
