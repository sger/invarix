//! The `invarix` command-line tool.

use clap::Parser;

// Declared now so the crate graph matches docs/DESIGN.md; real use arrives in M1.4.
// Remove these lines once the CLI uses items from these crates.
use invarix_core as _;
use invarix_swift as _;

/// Migrates Swift code to Swift 6 concurrency. AI proposes, deterministic tools verify.
#[derive(Debug, Parser)]
#[command(name = "invarix", version, arg_required_else_help = true)]
struct Cli {}

fn main() {
    let _cli = Cli::parse();
}
