//! Parser-independent syntax tree (DESIGN.md "Scan: syntax rules", ADR 0001).
//!
//! Rules see only [`SyntaxTree`] and [`SyntaxNode`]; Tree-sitter types never leave this
//! module. The tree is converted once, eagerly, into owned nodes in document order.

use invarix_core::{LineIndex, OffsetError, Span};

/// Index of a node in [`SyntaxTree::nodes`].
pub type NodeId = usize;

/// One node of a syntax tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxNode {
    /// Grammar node kind, e.g. `class_declaration`, `attribute`, or a keyword like `actor`.
    pub kind: &'static str,
    /// Named nodes are grammar rules; anonymous nodes are keywords and punctuation.
    pub named: bool,
    /// Field name under which this node sits in its parent, e.g. `name`.
    pub field: Option<&'static str>,
    /// Resolved source range.
    pub span: Span,
    /// Parent node, `None` for the root.
    pub parent: Option<NodeId>,
    /// All children (named and anonymous) in order.
    pub children: Vec<NodeId>,
    /// Next named node with the same parent.
    pub next_named_sibling: Option<NodeId>,
    /// The parser could not make sense of this region.
    pub is_error: bool,
    /// The parser inserted this (empty) node to recover from an error.
    pub is_missing: bool,
}

impl SyntaxNode {
    /// The source text this node covers (empty if the span is not valid for `text`).
    pub fn text<'t>(&self, text: &'t str) -> &'t str {
        text.get(self.span.start.offset..self.span.end.offset)
            .unwrap_or("")
    }
}

/// A parsed source as rules see it.
pub trait SyntaxTree {
    /// All nodes in document (pre-order) order; index 0 is the root.
    fn nodes(&self) -> &[SyntaxNode];

    /// Whether the tree contains any ERROR or MISSING node.
    fn has_errors(&self) -> bool;

    /// Node by id.
    fn node(&self, id: NodeId) -> Option<&SyntaxNode> {
        self.nodes().get(id)
    }

    /// The child of `id` stored under `field`, if any.
    fn child_by_field(&self, id: NodeId, field: &str) -> Option<&SyntaxNode> {
        self.node(id)?
            .children
            .iter()
            .filter_map(|&child| self.node(child))
            .find(|child| child.field == Some(field))
    }
}

/// Tree produced by [`TreeSitterSwift`].
#[derive(Debug, Clone)]
pub(crate) struct SwiftTree {
    nodes: Vec<SyntaxNode>,
    has_errors: bool,
}

impl SyntaxTree for SwiftTree {
    fn nodes(&self) -> &[SyntaxNode] {
        &self.nodes
    }

    fn has_errors(&self) -> bool {
        self.has_errors
    }
}

/// Errors from building a syntax tree.
#[derive(Debug, thiserror::Error)]
pub enum SyntaxError {
    /// The bundled grammar is incompatible with the tree-sitter runtime.
    #[error("cannot load the Swift grammar: {0}")]
    Language(#[from] tree_sitter::LanguageError),
    /// Tree-sitter returned no tree (it only does so on cancellation or timeout).
    #[error("the Swift parser returned no tree")]
    NoTree,
    /// The parser reported a range that is not valid for the text.
    #[error("the Swift parser reported an invalid range: {0}")]
    Range(#[from] OffsetError),
}

/// Swift parser backed by `tree-sitter-swift`.
pub(crate) struct TreeSitterSwift {
    parser: tree_sitter::Parser,
}

impl TreeSitterSwift {
    pub(crate) fn new() -> Result<Self, SyntaxError> {
        let mut parser = tree_sitter::Parser::new();
        parser.set_language(&tree_sitter_swift::LANGUAGE.into())?;
        Ok(Self { parser })
    }

    /// Parses `line_index.text()` and converts the result into owned nodes.
    pub(crate) fn parse(&mut self, line_index: &LineIndex<'_>) -> Result<SwiftTree, SyntaxError> {
        let text = line_index.text();
        let tree = self.parser.parse(text, None).ok_or(SyntaxError::NoTree)?;
        let has_errors = tree.root_node().has_error();
        let nodes = convert(&tree, line_index)?;
        Ok(SwiftTree { nodes, has_errors })
    }
}

/// Pre-order walk with a cursor (no recursion, so deep input cannot overflow the stack).
fn convert(
    tree: &tree_sitter::Tree,
    line_index: &LineIndex<'_>,
) -> Result<Vec<SyntaxNode>, SyntaxError> {
    let mut nodes: Vec<SyntaxNode> = Vec::new();
    let mut ancestors: Vec<NodeId> = Vec::new();
    let mut cursor = tree.walk();

    loop {
        let node = cursor.node();
        let id = nodes.len();
        let parent = ancestors.last().copied();
        nodes.push(SyntaxNode {
            kind: node.kind(),
            named: node.is_named(),
            field: cursor.field_name(),
            span: line_index.span(node.start_byte(), node.end_byte())?,
            parent,
            children: Vec::new(),
            next_named_sibling: None,
            is_error: node.is_error(),
            is_missing: node.is_missing(),
        });
        if let Some(parent_node) = parent.and_then(|p| nodes.get_mut(p)) {
            parent_node.children.push(id);
        }

        if cursor.goto_first_child() {
            ancestors.push(id);
            continue;
        }
        loop {
            if cursor.goto_next_sibling() {
                break;
            }
            if !cursor.goto_parent() {
                link_named_siblings(&mut nodes);
                return Ok(nodes);
            }
            ancestors.pop();
        }
    }
}

fn link_named_siblings(nodes: &mut [SyntaxNode]) {
    for parent in 0..nodes.len() {
        let children = match nodes.get(parent) {
            Some(node) => node.children.clone(),
            None => continue,
        };
        let mut next_named: Option<NodeId> = None;
        for &child in children.iter().rev() {
            let named = match nodes.get_mut(child) {
                Some(node) => {
                    node.next_named_sibling = next_named;
                    node.named
                }
                None => continue,
            };
            if named {
                next_named = Some(child);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn parse(text: &str) -> Result<SwiftTree, SyntaxError> {
        TreeSitterSwift::new()?.parse(&LineIndex::new(text))
    }

    #[test]
    fn root_is_source_file_and_nodes_are_in_document_order() -> TestResult {
        let tree = parse("let a = 1\nlet b = 2\n")?;
        let nodes = tree.nodes();
        assert_eq!(nodes.first().map(|n| n.kind), Some("source_file"));
        assert_eq!(nodes.first().and_then(|n| n.parent), None);
        let starts: Vec<usize> = nodes.iter().map(|n| n.span.start.offset).collect();
        let mut sorted = starts.clone();
        sorted.sort();
        assert_eq!(starts, sorted);
        assert!(!tree.has_errors());
        Ok(())
    }

    #[test]
    fn links_parent_fields_and_named_siblings() -> TestResult {
        let text = "final class Counter: @unchecked Sendable {}\n";
        let tree = parse(text)?;
        let attribute = tree
            .nodes()
            .iter()
            .position(|n| n.kind == "attribute")
            .ok_or("no attribute")?;
        let attr = tree.node(attribute).ok_or("no node")?;
        assert_eq!(attr.text(text), "@unchecked");
        assert_eq!((attr.span.start.line, attr.span.start.column), (1, 22));

        let class = attr.parent.ok_or("no parent")?;
        assert_eq!(tree.node(class).map(|n| n.kind), Some("class_declaration"));
        let name = tree.child_by_field(class, "name").ok_or("no name field")?;
        assert_eq!(name.text(text), "Counter");

        let next = attr
            .next_named_sibling
            .and_then(|id| tree.node(id))
            .ok_or("no sibling")?;
        assert_eq!(next.kind, "inheritance_specifier");
        assert_eq!(next.text(text), "Sendable");
        Ok(())
    }

    #[test]
    fn reports_errors_and_missing_nodes() -> TestResult {
        let tree = parse("actor A {\n    func f() { g() ) }\n")?;
        assert!(tree.has_errors());
        assert!(tree.nodes().iter().any(|n| n.is_error || n.is_missing));
        Ok(())
    }

    #[test]
    fn spans_are_resolved_after_crlf_and_multibyte_text() -> TestResult {
        let text = "// 🐶\r\nlet 名前 = 1\r\n";
        let tree = parse(text)?;
        let ident = tree
            .nodes()
            .iter()
            .find(|n| n.kind == "simple_identifier")
            .ok_or("no identifier")?;
        assert_eq!(ident.text(text), "名前");
        assert_eq!(
            (
                ident.span.start.line,
                ident.span.start.column,
                ident.span.start.utf16_column
            ),
            (2, 5, 5)
        );
        assert_eq!(
            (ident.span.end.column, ident.span.end.utf16_column),
            (11, 7)
        );
        Ok(())
    }
}
