//! The command line: argument parsing and the exit-code contract.
//!
//! Exit codes (docs/foundations.md): 0 success, 1 blocking findings, 2 usage or
//! internal error. clap gives 2 for a usage error and 0 for `--help` and
//! `--version`. A hook always exits 0: a harness reads a deny from stdout.

use std::ffi::OsString;
use std::io::Write;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use crate::hook;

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
        Err(error) => {
            // A failed write to a closed stream leaves the exit code as the only signal.
            let _ = error.print();
            ExitCode::from(u8::try_from(error.exit_code()).unwrap_or(2))
        }
    }
}
