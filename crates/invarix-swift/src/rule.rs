//! The `Rule` trait and what a rule gets to see.

use invarix_core::{
    Capability, Confidence, FINDING_SCHEMA_VERSION, Finding, FindingClass, LineIndex, Reference,
    Severity, Source, Span,
};

use crate::syntax::{SyntaxNode, SyntaxTree};

/// A reference stored in rule metadata (static, converted into [`Reference`] on output).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StaticReference {
    /// Stable id.
    pub id: &'static str,
    /// Human-readable title.
    pub title: &'static str,
    /// Verified URL.
    pub url: &'static str,
}

impl StaticReference {
    /// Owned copy for a [`Finding`].
    pub fn to_reference(&self) -> Reference {
        Reference {
            id: self.id.to_owned(),
            title: self.title.to_owned(),
            url: self.url.to_owned(),
        }
    }
}

/// Static description of a rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleMeta {
    /// Stable id, e.g. `IX-SW-001`.
    pub id: &'static str,
    /// Short kebab-case name, e.g. `unchecked-sendable`.
    pub name: &'static str,
    /// One-line description.
    pub summary: &'static str,
    /// Class of every finding the rule produces.
    pub class: FindingClass,
    /// Severity unless configured otherwise.
    pub default_severity: Severity,
    /// Confidence of every finding the rule produces.
    pub confidence: Confidence,
    /// Sources every finding cites.
    pub references: &'static [StaticReference],
}

/// Everything a rule may look at for one source.
pub struct RuleContext<'a> {
    /// The source being scanned.
    pub source: &'a Source,
    /// Line table of `source`.
    pub line_index: &'a LineIndex<'a>,
    /// Parsed tree of `source`.
    pub tree: &'a dyn SyntaxTree,
}

impl RuleContext<'_> {
    /// Source text covered by `node`.
    pub fn text(&self, node: &SyntaxNode) -> &str {
        node.text(self.source.text())
    }

    /// Builds a finding with the rule's metadata. `evidence` is the exact source text
    /// under `span`.
    pub fn finding(&self, meta: &RuleMeta, span: Span, message: String) -> Finding {
        let evidence = self
            .source
            .text()
            .get(span.start.offset..span.end.offset)
            .unwrap_or("")
            .to_owned();
        Finding {
            schema_version: FINDING_SCHEMA_VERSION,
            rule_id: meta.id.to_owned(),
            class: meta.class,
            severity: meta.default_severity,
            confidence: meta.confidence,
            source_id: self.source.id().clone(),
            path: self.source.path().map(str::to_owned),
            range: span,
            related: Vec::new(),
            message,
            evidence,
            references: meta
                .references
                .iter()
                .map(StaticReference::to_reference)
                .collect(),
            assumptions: Vec::new(),
            capabilities: vec![Capability::Syntax],
        }
    }
}

/// A syntax rule. Rules are registered in [`crate::registry`] and run in a fixed order.
///
/// `check` must be deterministic and must not panic on any tree, including trees with
/// ERROR nodes.
pub trait Rule: Sync {
    /// Static metadata.
    fn meta(&self) -> &RuleMeta;

    /// Appends this rule's findings for `ctx` to `out`.
    fn check(&self, ctx: &RuleContext<'_>, out: &mut Vec<Finding>);
}
