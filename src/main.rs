//! The `proctor` command. All behaviour is in the library; this file only runs it.

use std::process::ExitCode;

fn main() -> ExitCode {
    proctor::cli::run(std::env::args_os())
}
