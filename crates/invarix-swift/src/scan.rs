//! Scanning one source: parse, run every rule, report partial analysis, sort.

use invarix_core::{Confidence, Finding, FindingClass, Language, LineIndex, Severity, Source};

use crate::registry;
use crate::rule::{RuleContext, RuleMeta};
use crate::syntax::{SyntaxError, TreeSitterSwift};

/// Engine-reserved id for "the file did not parse cleanly; analysis is partial".
/// It is not a rule and is not in the registry.
pub const PARTIAL_ANALYSIS_ID: &str = "IX-SW-000";

static PARTIAL_ANALYSIS: RuleMeta = RuleMeta {
    id: PARTIAL_ANALYSIS_ID,
    name: "partial-analysis",
    summary: "The file contains syntax errors; findings for it may be incomplete.",
    class: FindingClass::Recommendation,
    default_severity: Severity::Info,
    confidence: Confidence::High,
    references: &[],
};

/// Errors that stop a scan. Malformed Swift is **not** an error: it yields an
/// [`PARTIAL_ANALYSIS_ID`] finding instead.
#[derive(Debug, thiserror::Error)]
pub enum ScanError {
    /// The parser failed (not the input).
    #[error(transparent)]
    Syntax(#[from] SyntaxError),
}

/// Scans Swift sources. Reuse one scanner for many sources.
pub struct Scanner {
    parser: TreeSitterSwift,
}

impl Scanner {
    /// Creates a scanner (loads the Swift grammar).
    pub fn new() -> Result<Self, ScanError> {
        Ok(Self {
            parser: TreeSitterSwift::new()?,
        })
    }

    /// Findings for `source`, sorted by start offset, then rule id.
    pub fn scan(&mut self, source: &Source) -> Result<Vec<Finding>, ScanError> {
        match source.language() {
            Language::Swift => {}
        }
        let line_index = LineIndex::new(source.text());
        let tree = self.parser.parse(&line_index)?;
        let ctx = RuleContext {
            source,
            line_index: &line_index,
            tree: &tree,
        };

        let mut findings = Vec::new();
        for rule in registry::rules() {
            rule.check(&ctx, &mut findings);
        }
        if let Some(finding) = partial_analysis(&ctx) {
            findings.push(finding);
        }
        findings.sort_by(|a, b| {
            (a.range.start.offset, &a.rule_id, a.range.end.offset).cmp(&(
                b.range.start.offset,
                &b.rule_id,
                b.range.end.offset,
            ))
        });
        Ok(findings)
    }
}

/// One finding for the first ERROR or MISSING node, if the tree has any.
///
/// The range is the whole problem node (an ERROR region can span many lines). `evidence`
/// is left empty: the region is not "the text that triggered" anything, and copying it
/// would dump large parts of the file into the output. The message names the lines.
fn partial_analysis(ctx: &RuleContext<'_>) -> Option<Finding> {
    if !ctx.tree.has_errors() {
        return None;
    }
    let nodes = ctx.tree.nodes();
    let problems: Vec<_> = nodes
        .iter()
        .filter(|n| n.is_error || n.is_missing)
        .collect();
    // `has_errors` implies at least one such node; fall back to the root just in case.
    let at = problems.first().copied().or(nodes.first())?;
    let (start, end) = (at.span.start.line, at.span.end.line);
    let what = if at.is_missing {
        format!("expected `{}` at line {start}", at.kind)
    } else if start == end {
        format!("line {start} could not be parsed")
    } else {
        format!("lines {start}-{end} could not be parsed")
    };
    let count = problems.len().max(1);
    let message = format!(
        "Syntax error: {what} ({count} syntax problem{} in this file). \
         Findings for this file may be incomplete.",
        if count == 1 { "" } else { "s" },
    );
    let mut finding = ctx.finding(&PARTIAL_ANALYSIS, at.span, message);
    finding.evidence.clear();
    Some(finding)
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn scan(text: &str) -> Result<Vec<Finding>, ScanError> {
        Scanner::new()?.scan(&Source::from_stdin(Language::Swift, text.to_owned()))
    }

    #[test]
    fn clean_source_has_no_engine_findings() -> TestResult {
        let findings = scan("struct Point { var x = 0 }\n")?;
        assert!(findings.iter().all(|f| f.rule_id != PARTIAL_ANALYSIS_ID));
        Ok(())
    }

    #[test]
    fn malformed_source_reports_partial_analysis() -> TestResult {
        let text = "actor Queue {\n    func push() { items.append(1) ) }\n";
        let findings = scan(text)?;
        let partial: Vec<_> = findings
            .iter()
            .filter(|f| f.rule_id == PARTIAL_ANALYSIS_ID)
            .collect();
        assert_eq!(partial.len(), 1);
        let finding = partial.first().ok_or("no finding")?;
        assert_eq!(finding.class, FindingClass::Recommendation);
        assert_eq!(finding.severity, Severity::Info);
        assert_eq!(finding.range.start.line, 2);
        assert!(finding.message.contains("may be incomplete"));
        Ok(())
    }

    #[test]
    fn scanning_is_deterministic() -> TestResult {
        let text = "class A {\n  func f( {\n}\n";
        assert_eq!(scan(text)?, scan(text)?);
        Ok(())
    }

    mod never_panics {
        use super::*;
        use proptest::prelude::*;

        proptest! {
            #![proptest_config(ProptestConfig::with_cases(128))]

            #[test]
            fn on_arbitrary_text(text in "\\PC{0,200}") {
                let result = scan(&text);
                prop_assert!(result.is_ok());
            }

            #[test]
            fn on_swift_like_fragments(
                pieces in prop::collection::vec(
                    prop::sample::select(vec![
                        "class ", "actor ", "struct ", "C", ": ", "@unchecked ", "Sendable",
                        "{", "}", "(", ")", "\n", "\r\n", "func f() ", "var x = 0", "🐶", "//", "\"",
                    ]),
                    0..40,
                )
            ) {
                let result = scan(&pieces.concat());
                prop_assert!(result.is_ok());
            }
        }
    }
}
