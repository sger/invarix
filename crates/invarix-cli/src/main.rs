//! The `invarix` command-line tool.
//!
//! Exit codes (DESIGN.md "CLI and configuration"): 0 no findings at or above `--fail-on`,
//! 1 findings at or above `--fail-on`, 2 usage or input error, 3 internal error.
//! Results go to stdout; errors and the summary go to stderr.

mod error;
mod output;
mod scan;
mod workspace;

use std::process::ExitCode;

use clap::{Parser, Subcommand};

/// Migrates Swift code to Swift 6 concurrency. AI proposes, deterministic tools verify.
#[derive(Debug, Parser)]
#[command(name = "invarix", version, arg_required_else_help = true)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Run the syntax rules on Swift files, directories or stdin (no compiler, no network).
    Scan(scan::ScanArgs),
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match &cli.command {
        Command::Scan(args) => scan::run(args),
    };
    match result {
        Ok(outcome) => ExitCode::from(outcome.exit_code()),
        Err(err) => {
            eprintln!("invarix: error: {err}");
            ExitCode::from(err.exit_code())
        }
    }
}
