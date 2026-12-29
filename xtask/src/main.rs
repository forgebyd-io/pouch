//! Pouch workspace validation commands.

mod commands;

use std::{env, ffi::OsStr, process::ExitCode};

use commands::GateResult;

struct Command {
    name: &'static str,
    description: &'static str,
    run: fn() -> GateResult,
}

const COMMANDS: [Command; 7] = [
    Command {
        name: "fmt",
        description: "Check workspace formatting",
        run: commands::fmt::run,
    },
    Command {
        name: "lint",
        description: "Run workspace Clippy checks",
        run: commands::lint::run,
    },
    Command {
        name: "check",
        description: "Check compilation on the development pin and MSRV",
        run: commands::check::run,
    },
    Command {
        name: "test",
        description: "Run workspace unit and integration tests",
        run: commands::test::run,
    },
    Command {
        name: "doc",
        description: "Build workspace documentation and run doctests",
        run: commands::doc::run,
    },
    Command {
        name: "audit",
        description: "Check dependency advisories, licenses, bans, and sources",
        run: commands::audit::run,
    },
    Command {
        name: "ci",
        description: "Run all six workspace quality gates",
        run: commands::ci::run,
    },
];

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let Some((name, options)) = args.split_first() else {
        return usage_error("a command is required");
    };

    if is_help(name) && options.is_empty() {
        println!("Usage: cargo xtask <COMMAND> [--help]\n\nCommands:");
        for command in &COMMANDS {
            println!("  {:<7} {}", command.name, command.description);
        }
        println!("\nUse -h or --help to show help for xtask or a command.");
        return ExitCode::SUCCESS;
    }

    let Some(command) = COMMANDS.iter().find(|command| name == command.name) else {
        return usage_error(&format!("unknown command {name:?}"));
    };

    match options {
        [] => match (command.run)() {
            Ok(()) => ExitCode::SUCCESS,
            Err(failure) => {
                eprintln!("error: {}", failure.message);
                failure.code
            }
        },
        [option] if is_help(option) => {
            println!(
                "Usage: cargo xtask {}\n\n{}",
                command.name, command.description
            );
            ExitCode::SUCCESS
        }
        [option, ..] => usage_error(&format!(
            "unexpected argument {option:?} for {}",
            command.name
        )),
    }
}

fn is_help(argument: &OsStr) -> bool {
    argument == "-h" || argument == "--help"
}

fn usage_error(message: &str) -> ExitCode {
    eprintln!("error: {message}\nRun cargo xtask --help for usage.");
    ExitCode::from(2)
}
