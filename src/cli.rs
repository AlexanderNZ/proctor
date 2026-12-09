//! The command line: argument parsing and the exit-code contract.
//!
//! Exit codes (docs/foundations.md): 0 success, 1 blocking findings, 2 usage or
//! internal error. clap gives 2 for a usage error and 0 for `--help` and
//! `--version`.

use std::ffi::OsString;
use std::process::ExitCode;

use clap::Parser;

/// Programming rules as deterministic checks for code that coding agents and
/// people write.
#[derive(Debug, Parser)]
#[command(name = "proctor", version, about, arg_required_else_help = true)]
struct Cli {}

/// Parse the arguments and run the command. Returns the process exit code.
pub fn run<I, T>(args: I) -> ExitCode
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    match Cli::try_parse_from(args) {
        Ok(Cli {}) => ExitCode::SUCCESS,
        Err(error) => {
            // A failed write to a closed stream leaves the exit code as the only signal.
            let _ = error.print();
            ExitCode::from(u8::try_from(error.exit_code()).unwrap_or(2))
        }
    }
}
