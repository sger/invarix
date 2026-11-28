//! Swift application of Invarix: syntax rules and compiler diagnostics for Swift 6
//! concurrency migration.
//!
//! Empty in milestone M0.1; scanning arrives in M1. This crate stays synchronous and has
//! no network access.

// Declared now so the crate graph matches docs/DESIGN.md; real use arrives in M1.
// Remove this line once the crate uses `invarix_core` items.
use invarix_core as _;

// The parser experiment (M0.2, tests/parser_experiment.rs) is the only user of these
// optional dependencies; this keeps cargo's `unused_dependencies` lint quiet when the
// `parser-experiment` feature is on. Revisit when ADR 0001 is accepted.
#[cfg(feature = "parser-experiment")]
use tree_sitter as _;
#[cfg(feature = "parser-experiment")]
use tree_sitter_swift as _;
