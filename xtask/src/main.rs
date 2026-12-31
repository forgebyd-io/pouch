//! Pouch workspace validation commands.

mod commands;

use std::{
    env,
    ffi::{OsStr, OsString},
    path::Path,
    process::ExitCode,
};

use commands::GateResult;

struct Command {
    name: &'static str,
    description: &'static str,
    action: Action,
}

enum Action {
    NoArgs(fn() -> GateResult),
    RunDirectory(fn(&Path) -> GateResult),
    Platform,
}

const COMMANDS: [Command; 12] = [
    Command {
        name: "fmt",
        description: "Check workspace formatting",
        action: Action::NoArgs(commands::fmt::run),
    },
    Command {
        name: "lint",
        description: "Run workspace Clippy checks",
        action: Action::NoArgs(commands::lint::run),
    },
    Command {
        name: "check",
        description: "Check compilation on the development pin and MSRV",
        action: Action::NoArgs(commands::check::run),
    },
    Command {
        name: "platform",
        description: "Cross-check, lint, and build Apple Silicon tests and benchmarks",
        action: Action::Platform,
    },
    Command {
        name: "test",
        description: "Run workspace unit and integration tests",
        action: Action::NoArgs(commands::test::run),
    },
    Command {
        name: "doc",
        description: "Build workspace documentation and run doctests",
        action: Action::NoArgs(commands::doc::run),
    },
    Command {
        name: "audit",
        description: "Check dependency advisories, licenses, bans, and sources",
        action: Action::NoArgs(commands::audit::run),
    },
    Command {
        name: "ci",
        description: "Run all six workspace quality gates",
        action: Action::NoArgs(commands::ci::run),
    },
    Command {
        name: "bench",
        description: "Run the benchmark infrastructure smoke workload",
        action: Action::NoArgs(commands::bench::run),
    },
    Command {
        name: "db-smoke",
        description: "Run the PostgreSQL, MySQL, and SQLite infrastructure smoke",
        action: Action::NoArgs(commands::db::smoke),
    },
    Command {
        name: "db-test",
        description: "Verify disposable database environment lifecycle and isolation",
        action: Action::NoArgs(commands::db::test),
    },
    Command {
        name: "db-cleanup",
        description: "Recover resources from an abandoned database smoke run",
        action: Action::RunDirectory(commands::db::cleanup),
    },
];

enum Invocation<'a> {
    Help,
    CommandHelp(&'static Command),
    Run(fn() -> GateResult),
    Cleanup(fn(&Path) -> GateResult, &'a Path),
}

fn route(args: &[OsString]) -> Result<Invocation<'_>, String> {
    let Some((name, options)) = args.split_first() else {
        return Err("a command is required".into());
    };
    if is_help(name) && options.is_empty() {
        return Ok(Invocation::Help);
    }
    let command = COMMANDS
        .iter()
        .find(|command| name == command.name)
        .ok_or_else(|| format!("unknown command {name:?}"))?;
    if matches!(options, [option] if is_help(option)) {
        return Ok(Invocation::CommandHelp(command));
    }
    match (&command.action, options) {
        (Action::NoArgs(run), []) => Ok(Invocation::Run(*run)),
        (Action::RunDirectory(run), [directory]) => {
            Ok(Invocation::Cleanup(*run, Path::new(directory)))
        }
        (Action::RunDirectory(_), []) => Err("db-cleanup requires a run directory".into()),
        (Action::Platform, [operation, target])
            if operation == "check" && target == "macos-arm64" =>
        {
            Ok(Invocation::Run(commands::platform::macos_arm64::run))
        }
        (Action::Platform, [operation, help]) if operation == "check" && is_help(help) => {
            Ok(Invocation::CommandHelp(command))
        }
        (Action::Platform, [operation, target, help])
            if operation == "check" && target == "macos-arm64" && is_help(help) =>
        {
            Ok(Invocation::CommandHelp(command))
        }
        (Action::Platform, _) => Err("expected platform check macos-arm64".into()),
        (_, [option, ..]) => Err(format!(
            "unexpected argument {option:?} for {}",
            command.name
        )),
    }
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    #[cfg(windows)]
    if let Some((name, options)) = args.split_first() {
        if name == "--pouch-compose-worker" {
            return finish(commands::db::compose_worker(options));
        }
    }
    let result = match route(&args) {
        Ok(Invocation::Help) => {
            println!("Usage: cargo xtask <COMMAND> [--help]\n\nCommands:");
            for command in &COMMANDS {
                println!("  {:<11} {}", command.name, command.description);
            }
            println!("\nUse -h or --help to show help for xtask or a command.");
            return ExitCode::SUCCESS;
        }
        Ok(Invocation::CommandHelp(command)) => {
            let argument = match command.action {
                Action::RunDirectory(_) => " <RUN_DIRECTORY>",
                Action::Platform => " check macos-arm64",
                Action::NoArgs(_) => "",
            };
            println!(
                "Usage: cargo xtask {}{argument}\n\n{}",
                command.name, command.description
            );
            return ExitCode::SUCCESS;
        }
        Ok(Invocation::Run(run)) => run(),
        Ok(Invocation::Cleanup(run, directory)) => run(directory),
        Err(error) => return usage_error(&error),
    };
    finish(result)
}

fn finish(result: GateResult) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("error: {}", failure.message);
            failure.code
        }
    }
}

fn is_help(argument: &OsStr) -> bool {
    argument == "-h" || argument == "--help"
}

fn usage_error(message: &str) -> ExitCode {
    eprintln!("error: {message}\nRun cargo xtask --help for usage.");
    ExitCode::from(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arguments(values: &[&str]) -> Vec<OsString> {
        values.iter().map(OsString::from).collect()
    }

    #[test]
    fn benchmark_command_routing() {
        assert!(matches!(
            route(&arguments(&["bench"])),
            Ok(Invocation::Run(_))
        ));
        assert!(matches!(
            route(&arguments(&["bench", "--help"])),
            Ok(Invocation::CommandHelp(command)) if command.name == "bench"
        ));
        assert!(matches!(
            route(&arguments(&["bench", "unexpected"])),
            Err(error) if error.contains("unexpected argument")
        ));
    }

    #[test]
    fn platform_command_routing() {
        assert!(matches!(
            route(&arguments(&["platform", "check", "macos-arm64"])),
            Ok(Invocation::Run(_))
        ));
        for args in [
            &["platform", "--help"][..],
            &["platform", "check", "--help"][..],
            &["platform", "check", "macos-arm64", "--help"][..],
        ] {
            assert!(matches!(
                route(&arguments(args)),
                Ok(Invocation::CommandHelp(command)) if command.name == "platform"
            ));
        }
        for args in [
            &["platform"][..],
            &["platform", "check"][..],
            &["platform", "check", "linux-arm64"][..],
            &["platform", "test", "macos-arm64"][..],
            &["platform", "check", "macos-arm64", "extra"][..],
        ] {
            assert!(route(&arguments(args)).is_err());
        }
    }

    #[test]
    fn database_command_routes() {
        for name in ["db-smoke", "db-test"] {
            let args = arguments(&[name]);
            assert!(matches!(route(&args), Ok(Invocation::Run(_))));
        }
        let args = arguments(&["db-cleanup", "/tmp/example"]);
        assert!(
            matches!(route(&args), Ok(Invocation::Cleanup(_, path)) if path == Path::new("/tmp/example"))
        );
    }

    #[test]
    fn database_help_and_invalid_arguments() {
        let args = arguments(&["db-cleanup", "--help"]);
        assert!(
            matches!(route(&args), Ok(Invocation::CommandHelp(command)) if command.name == "db-cleanup")
        );
        let args = arguments(&["db-cleanup"]);
        assert!(matches!(route(&args), Err(error) if error.contains("requires a run directory")));
        for arguments in [
            &["db-smoke", "unexpected"][..],
            &["db-cleanup", "/tmp/example", "unexpected"][..],
        ] {
            let args = self::arguments(arguments);
            assert!(matches!(route(&args), Err(error) if error.contains("unexpected argument")));
        }
    }
}
