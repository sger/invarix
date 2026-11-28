//! IX-SW-001: `@unchecked Sendable` conformance.
//!
//! Tree shape (ADR 0001, gap 1): tree-sitter-swift does not nest `@unchecked` inside the
//! conformance. The `attribute` is a child of the declaration, immediately followed by
//! the `inheritance_specifier` it modifies:
//!
//! ```text
//! class_declaration: … ':' attribute("@unchecked") inheritance_specifier("Sendable") …
//! ```
//!
//! This holds for classes, structs, enums, extensions and conformances listed after
//! other protocols, and inside ERROR regions of malformed files.

use invarix_core::{Confidence, Finding, FindingClass, Severity, Span};

use crate::rule::{Rule, RuleContext, RuleMeta, StaticReference};
use crate::syntax::{NodeId, SyntaxNode};

/// The rule.
pub struct UncheckedSendable;

static META: RuleMeta = RuleMeta {
    id: "IX-SW-001",
    name: "unchecked-sendable",
    summary: "`@unchecked Sendable` conformance: the compiler does not check the type's thread safety.",
    class: FindingClass::Pattern,
    default_severity: Severity::Warning,
    confidence: Confidence::High,
    references: &[StaticReference {
        id: "swift-migration-guide-manual-synchronization",
        title: "Migrating to Swift 6: Common Compiler Errors, Manual Synchronization",
        // Verified 2026-11-28: HTTP 200; the page's DocC data has the heading
        // "Manual Synchronization" describing `unchecked` Sendable conformances.
        url: "https://www.swift.org/migration/documentation/swift-6-concurrency-migration-guide/commonproblems/#Manual-Synchronization",
    }],
};

impl Rule for UncheckedSendable {
    fn meta(&self) -> &RuleMeta {
        &META
    }

    fn check(&self, ctx: &RuleContext<'_>, out: &mut Vec<Finding>) {
        let tree = ctx.tree;
        for (id, node) in tree.nodes().iter().enumerate() {
            if node.kind != "attribute" || ctx.text(node) != "@unchecked" {
                continue;
            }
            let Some(conformance) = node.next_named_sibling.and_then(|next| tree.node(next)) else {
                continue;
            };
            if conformance.kind != "inheritance_specifier" || !is_sendable(ctx.text(conformance)) {
                continue;
            }
            let span = Span {
                start: node.span.start,
                end: conformance.span.end,
            };
            let name = node.parent.and_then(|parent| type_name(ctx, parent, id));
            out.push(ctx.finding(&META, span, message(name)));
        }
    }
}

fn is_sendable(text: &str) -> bool {
    matches!(text, "Sendable" | "Swift.Sendable")
}

/// Name of the declaration that holds the conformance. Only children **before** the
/// inheritance clause's `:` count: inside an ERROR region, tree-sitter can attach a `name`
/// field to a later member (e.g. a method), so the first `name` field is not reliable.
/// Prefers the `name` field; otherwise the last identifier before the `:`.
fn type_name<'a>(ctx: &'a RuleContext<'_>, parent: NodeId, attribute: NodeId) -> Option<&'a str> {
    let tree = ctx.tree;
    let mut candidate: Option<&SyntaxNode> = None;
    for &child_id in &tree.node(parent)?.children {
        if child_id >= attribute {
            break;
        }
        let child = tree.node(child_id)?;
        if child.field == Some("name") {
            return Some(ctx.text(child));
        }
        match child.kind {
            "type_identifier" | "simple_identifier" | "user_type" => candidate = Some(child),
            ":" => break,
            _ => {}
        }
    }
    candidate.map(|node| ctx.text(node))
}

fn message(name: Option<&str>) -> String {
    let subject = match name {
        Some(name) => format!("`{name}` is"),
        None => "This type is".to_owned(),
    };
    format!(
        "{subject} marked `@unchecked Sendable`: the compiler no longer checks that it is \
         safe to share across concurrency domains, so responsibility for thread safety moves \
         to the implementation. This is a syntax pattern, not proof of a data race; review \
         that all mutable state is protected by synchronization."
    )
}
