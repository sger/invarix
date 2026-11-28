//! Swift application of Invarix: syntax rules for Swift 6 concurrency migration.
//!
//! [`Scanner`] parses a [`invarix_core::Source`] with Tree-sitter (ADR 0001), exposes the
//! result to rules only through the parser-independent [`SyntaxTree`] trait, runs every
//! rule in [`registry::rules`] in a fixed order and returns sorted findings.
//!
//! This crate stays synchronous and has no network access.

pub mod registry;
pub mod rule;
pub mod rules;
pub mod scan;
pub mod syntax;

pub use rule::{Rule, RuleContext, RuleMeta, StaticReference};
pub use scan::{PARTIAL_ANALYSIS_ID, ScanError, Scanner};
pub use syntax::{NodeId, SyntaxNode, SyntaxTree};
