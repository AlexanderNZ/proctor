//! The command line: argument parsing and the exit-code contract.
//!
//! Exit codes (docs/foundations.md): 0 success, 1 blocking findings, 2 usage or
//! internal error. clap gives 2 for a usage error and 0 for `--help` and
//! `--version`. A hook always exits 0: a harness reads a deny from stdout.

use std::ffi::OsString;
use std::io::{IsTerminal, Write};
use std::process::ExitCode;

use anstream::AutoStream;
use anstream::ColorChoice;
use clap::{Parser, Subcommand};

use crate::config::Environment;
use crate::output::Format;
use crate::{check, draft, explain, hook, packs};

/// Programming rules as deterministic checks for code that coding agents and
/// people write.
#[derive(Debug, Parser)]
#[command(name = "proctor", version, about, arg_required_else_help = true)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Commands that a coding harness runs as a hook: pre-tool and post-tool.
    Hook {
        #[command(subcommand)]
        hook: Hook,
    },
    /// Check the files git would commit against the rules the repository turned on.
    ///
    /// Reads the `[packs]`, `[rules]` and `[check]` tables of `.proctor/config.toml`. Prints each finding on stdout
    /// and everything else on stderr. Exits 0 when no required finding exists,
    /// 1 when at least one does, and 2 when proctor could not do its job.
    ///
    /// A report-only finding is not printed and never fails the check. It is
    /// appended to the findings log in the state folder.
    Check {
        /// Fail on a flagged finding as well as a required one.
        #[arg(long)]
        strict: bool,
        /// Print the report-only findings too, each marked `report-only`. The
        /// exit code stays the same, and they are still written to the log.
        #[arg(long)]
        include_report_only: bool,
        /// How to write the findings. The default is `full` when stdout is a
        /// terminal, and `concise` when it is not. `agent` is short text for a
        /// coding agent, and leaves report-only findings out. `sarif` is for
        /// code scanning.
        #[arg(long, value_enum)]
        format: Option<Format>,
        /// Write no colour, whatever the terminal is. Colour is also off when
        /// stdout is not a terminal and when `NO_COLOR` is set.
        #[arg(long)]
        no_color: bool,
    },
    /// Print the long explanation of a rule, or the facts of a pack.
    ///
    /// For a rule: what it catches, why it matters, and examples. For a pack: what it is for,
    /// what it needs, and each of its rules with its recommended level.
    ///
    /// Each finding that `check` prints in the `full` format ends with the line
    /// `see: proctor explain <slug>`. An unknown name exits 2 and lists the known rules and packs.
    Explain {
        /// The slug of a rule, for example `no-swallowed-error`, or the name of a pack, for example `core`.
        name: String,
    },
    /// Show what this repository could switch on: each pack, what it needs, and whether it is on here.
    ///
    /// Reads the `[packs]`, `[rules]` and `[check]` tables of `.proctor/config.toml` and the
    /// checked source files, and never writes a file. It works in a repository that has no
    /// `.proctor/` folder. Prints the list on stdout and exits 0. It exits 2 outside a git
    /// repository, when the `[packs]`, `[rules]` or `[check]` table is one that `proctor check`
    /// refuses, and when a source file cannot be read.
    ///
    /// The output is the same for a person and for an agent. A maintainer switches a pack on in
    /// `.proctor/config.toml`, and proctor never does.
    Packs,
    /// Commands about the layers of a repository: `draft`.
    Layers {
        #[command(subcommand)]
        layers: Layers,
    },
}

#[derive(Debug, Subcommand)]
enum Layers {
    /// Print a first `[layers]` table, from the code as it is.
    ///
    /// One layer for each folder of Rust and TypeScript source, one for each Java package
    /// directly under the base package of a Java project, and one for each Java test root. In
    /// each layer, a `may-import` list of exactly the imports that exist today. Reads the files that git would commit and
    /// never writes a file. It works in a repository that has no `.proctor/` folder, and it prints
    /// the same text for the same repository.
    ///
    /// The one thing it takes from `.proctor/config.toml` is `check.exclude`. It exits 0, and 2
    /// outside a git repository, with a file that is not TOML, with a `[check]` table that
    /// `proctor check` refuses, and with a source file that it cannot read. A wrong `[layers]`
    /// table does not stop it: it does not read that table.
    ///
    /// The draft describes and a person decides. A maintainer saves it as the `[layers]` table
    /// and deletes the imports that must not exist. proctor never saves it. An agent shows it to
    /// the maintainer.
    Draft,
}

#[derive(Debug, Subcommand)]
enum Hook {
    /// Refuse a tool call until the agent did what a gate requires first.
    ///
    /// Reads one `PreToolUse` hook input as JSON on stdin. Prints nothing to
    /// allow the call, or one JSON object to deny it. Always exits 0.
    PreTool,
    /// Record what a finished tool call did, so a gate can open.
    ///
    /// Reads one `PostToolUse` hook input as JSON on stdin. Prints nothing,
    /// whatever the input. Always exits 0.
    PostTool,
}

/// Parse the arguments and run the command. Returns the process exit code.
pub fn run<I, T>(args: I) -> ExitCode
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    match Cli::try_parse_from(args) {
        Ok(Cli {
            command: Command::Hook { hook },
        }) => {
            match hook {
                Hook::PreTool => {
                    if let Some(output) = hook::pre_tool() {
                        // A closed stdout leaves nothing to report to.
                        let _ = std::io::stdout().write_all(output.as_bytes());
                    }
                }
                Hook::PostTool => hook::post_tool(),
            }
            ExitCode::SUCCESS
        }
        Ok(Cli {
            command:
                Command::Check {
                    strict,
                    include_report_only,
                    format,
                    no_color,
                },
        }) => {
            let stdout = std::io::stdout();
            let format = format.unwrap_or_else(|| Format::default_for(stdout.is_terminal()));
            run_check(
                check::Options {
                    strict,
                    include_report_only,
                    format,
                },
                no_color,
            )
        }
        Ok(Cli {
            command: Command::Explain { name },
        }) => run_explain(&name),
        Ok(Cli {
            command: Command::Packs,
        }) => run_packs(),
        Ok(Cli {
            command: Command::Layers {
                layers: Layers::Draft,
            },
        }) => run_draft(),
        Err(error) => {
            // A failed write to a closed stream leaves the exit code as the only signal.
            let _ = error.print();
            ExitCode::from(u8::try_from(error.exit_code()).unwrap_or(2))
        }
    }
}

fn run_check(options: check::Options, no_color: bool) -> ExitCode {
    let report = match std::env::current_dir() {
        Ok(cwd) => check::run(&cwd, options, &Environment::from_process()),
        Err(error) => check::Report {
            stdout: String::new(),
            stderr: format!("proctor: error: cannot find the current folder: {error}\n"),
            exit_code: 2,
        },
    };
    // The stream takes the colour codes out of the text when the output is not a
    // terminal or `NO_COLOR` is set, and turns them into console calls on old Windows.
    let colour = if no_color {
        ColorChoice::Never
    } else {
        ColorChoice::Auto
    };
    let mut stdout = AutoStream::new(std::io::stdout(), colour);
    // A closed stream leaves the exit code as the only signal.
    let _ = stdout.write_all(report.stdout.as_bytes());
    let _ = std::io::stderr().write_all(report.stderr.as_bytes());
    ExitCode::from(report.exit_code)
}

fn run_explain(name: &str) -> ExitCode {
    match explain::explanation(name) {
        Ok(text) => {
            // A closed stream leaves the exit code as the only signal.
            let _ = std::io::stdout().write_all(text.as_bytes());
            ExitCode::SUCCESS
        }
        Err(message) => {
            let _ = writeln!(std::io::stderr(), "proctor: error: {message}");
            ExitCode::from(2)
        }
    }
}

fn run_packs() -> ExitCode {
    let report = match std::env::current_dir() {
        Ok(cwd) => packs::run(&cwd),
        Err(error) => check::Report::failed(&format!("cannot find the current folder: {error}")),
    };
    // A closed stream leaves the exit code as the only signal.
    let _ = std::io::stdout().write_all(report.stdout.as_bytes());
    let _ = std::io::stderr().write_all(report.stderr.as_bytes());
    ExitCode::from(report.exit_code)
}

fn run_draft() -> ExitCode {
    let report = match std::env::current_dir() {
        Ok(cwd) => draft::run(&cwd),
        Err(error) => check::Report::failed(&format!("cannot find the current folder: {error}")),
    };
    // A closed stream leaves the exit code as the only signal.
    let _ = std::io::stdout().write_all(report.stdout.as_bytes());
    let _ = std::io::stderr().write_all(report.stderr.as_bytes());
    ExitCode::from(report.exit_code)
}
