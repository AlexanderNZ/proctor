//! The command line: argument parsing and the exit-code contract.
//!
//! Exit codes (docs/foundations.md): 0 success, 1 blocking findings, 2 usage or
//! internal error. clap gives 2 for a usage error and 0 for `--help` and
//! `--version`. A hook always exits 0: a harness reads a deny from stdout.

use std::ffi::OsString;
use std::io::Write;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use crate::config::Environment;
use crate::output::Format;
use crate::{check, explain, hook};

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
    /// Reads the `[rules]` and `[check]` tables of `.proctor/config.toml`. Prints each finding on stdout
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
        /// How to write the findings.
        #[arg(long, value_enum, default_value = "concise")]
        format: Format,
    },
    /// Print the long explanation of a rule: what it catches, why it matters, and examples.
    ///
    /// Each finding that `check` prints in the `full` format ends with the line
    /// `see: proctor explain <slug>`. An unknown slug exits 2 and lists the known ones.
    Explain {
        /// The slug of the rule, for example `no-swallowed-error`.
        slug: String,
    },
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
                },
        }) => run_check(check::Options {
            strict,
            include_report_only,
            format,
        }),
        Ok(Cli {
            command: Command::Explain { slug },
        }) => run_explain(&slug),
        Err(error) => {
            // A failed write to a closed stream leaves the exit code as the only signal.
            let _ = error.print();
            ExitCode::from(u8::try_from(error.exit_code()).unwrap_or(2))
        }
    }
}

fn run_check(options: check::Options) -> ExitCode {
    let report = match std::env::current_dir() {
        Ok(cwd) => check::run(&cwd, options, &Environment::from_process()),
        Err(error) => check::Report {
            stdout: String::new(),
            stderr: format!("proctor: error: cannot find the current folder: {error}\n"),
            exit_code: 2,
        },
    };
    // A closed stream leaves the exit code as the only signal.
    let _ = std::io::stdout().write_all(report.stdout.as_bytes());
    let _ = std::io::stderr().write_all(report.stderr.as_bytes());
    ExitCode::from(report.exit_code)
}

fn run_explain(slug: &str) -> ExitCode {
    match explain::explanation(slug) {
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
