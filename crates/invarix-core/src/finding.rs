//! Findings: one result from any producer (a syntax rule, the compiler, the agent).
//!
//! See "Core data model" in `docs/DESIGN.md`. The serialised form is the public
//! `--format json` output; changing it requires bumping [`FINDING_SCHEMA_VERSION`].

use std::fmt;

use serde::Serialize;

use crate::line_index::Span;
use crate::source::SourceId;

/// Version of the serialised finding format.
pub const FINDING_SCHEMA_VERSION: u32 = 1;

/// What kind of evidence a finding rests on. The most important distinction in the
/// product: only [`FindingClass::CompilerConfirmed`] means the compiler reported it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingClass {
    /// The compiler reported it.
    CompilerConfirmed,
    /// A deterministic syntax match. Never a confirmed violation.
    Pattern,
    /// Derived from compiler or SourceKit information.
    Semantic,
    /// A likely risk that needs human judgement. Never a confirmed violation.
    Heuristic,
    /// Advice, not a problem.
    Recommendation,
}

/// How serious a finding is. Ordered: `Info < Warning < Error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// Informational.
    Info,
    /// Should be reviewed.
    Warning,
    /// Must be fixed.
    Error,
}

impl Severity {
    /// Lowercase name, as used in text and JSON output.
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Info => "info",
            Severity::Warning => "warning",
            Severity::Error => "error",
        }
    }
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// How sure the producer is that the finding is what it claims. Independent of severity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Confidence {
    /// Weak signal.
    Low,
    /// Plausible.
    Medium,
    /// Strong signal (for a syntax rule: the pattern matched exactly).
    High,
}

/// Verification level of the run that produced a finding (see "Inputs and capability
/// levels" in `docs/DESIGN.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Capability {
    /// Syntax only: no compiler, no tests.
    Syntax,
}

/// A source a finding cites.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct Reference {
    /// Stable id (later an id into the knowledge catalog).
    pub id: String,
    /// Human-readable title.
    pub title: String,
    /// Verified URL.
    pub url: String,
}

/// One result from any producer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    /// Always [`FINDING_SCHEMA_VERSION`] for findings built by this version.
    pub schema_version: u32,
    /// Rule id, e.g. `IX-SW-001`, or `swiftc` for compiler diagnostics.
    pub rule_id: String,
    /// Kind of evidence.
    pub class: FindingClass,
    /// Severity.
    pub severity: Severity,
    /// Confidence, independent of severity.
    pub confidence: Confidence,
    /// Source the finding is in.
    pub source_id: SourceId,
    /// Workspace-relative path, or `None` for stdin.
    pub path: Option<String>,
    /// Primary location.
    pub range: Span,
    /// Other relevant locations in the same source.
    pub related: Vec<Span>,
    /// What was found.
    pub message: String,
    /// The exact source text that triggered the finding.
    pub evidence: String,
    /// Sources the finding cites.
    pub references: Vec<Reference>,
    /// Swift configuration the finding depends on (empty: none).
    pub assumptions: Vec<String>,
    /// Verification level of the run.
    pub capabilities: Vec<Capability>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn severity_is_ordered() {
        assert!(Severity::Info < Severity::Warning);
        assert!(Severity::Warning < Severity::Error);
        assert_eq!(Severity::Warning.to_string(), "warning");
    }
}
