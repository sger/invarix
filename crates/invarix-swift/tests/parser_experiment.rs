//! Parser experiment for M0.2 (see `docs/adr/0001-swift-parser.md`).
//!
//! Parses every fixture in `fixtures/swift/parser/` with `tree-sitter-swift` and records,
//! per file:
//!
//! 1. whether the tree contains ERROR or MISSING nodes;
//! 2. whether the key construct is identifiable, and how: a dedicated node kind, a keyword
//!    token inside a modifier/declaration node, or a generic node plus a text match;
//! 3. whether the byte range of the matched node points at the expected source bytes,
//!    checked against an independent `find` on the raw bytes.
//!
//! The expectations below are the observed results with tree-sitter 0.26 and
//! tree-sitter-swift 0.7.4. A grammar upgrade that changes any of them fails this test.
//! It runs in the default suite; ADR 0001 (Accepted) makes it the grammar-upgrade canary.
//!
//! Print the results table with:
//! `cargo test -p invarix-swift --test parser_experiment -- --nocapture`

use std::error::Error;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use tree_sitter::{Node, Parser, Tree};

type TestResult = Result<(), Box<dyn Error>>;

/// How the key construct of a fixture is located in the tree.
#[derive(Debug, Clone, Copy)]
enum Probe {
    /// Nodes of a dedicated kind; the kind alone identifies the construct.
    Kind(&'static str),
    /// Nodes of kind `parent` with an anonymous keyword child of kind `token`.
    Token {
        parent: &'static str,
        token: &'static str,
    },
    /// Nodes of a generic kind whose source text equals `text`.
    Text {
        kind: &'static str,
        text: &'static str,
    },
}

impl Probe {
    fn describe(self) -> String {
        match self {
            Probe::Kind(kind) => format!("node kind `{kind}`"),
            Probe::Token { parent, token } => format!("`{parent}` with keyword `{token}`"),
            Probe::Text { kind, text } => format!("generic `{kind}` + text `{text}`"),
        }
    }

    fn matches(self, node: Node<'_>, src: &[u8]) -> bool {
        match self {
            Probe::Kind(kind) => node.kind() == kind,
            Probe::Token { parent, token } => {
                node.kind() == parent && {
                    let mut cursor = node.walk();
                    node.children(&mut cursor)
                        .any(|child| !child.is_named() && child.kind() == token)
                }
            }
            Probe::Text { kind, text } => {
                node.kind() == kind && src.get(node.byte_range()) == Some(text.as_bytes())
            }
        }
    }
}

/// One fixture and what tree-sitter is expected to produce for it.
struct Case {
    file: &'static str,
    /// Expected number of ERROR nodes and MISSING nodes.
    errors: usize,
    missing: usize,
    probe: Probe,
    /// Expected number of nodes matching the probe.
    count: usize,
    /// Exact source text of the first matching node.
    text: &'static str,
    /// The byte-range check searches for `text` after the first occurrence of this anchor
    /// (empty: from the start of the file).
    after: &'static str,
}

const CASES: &[Case] = &[
    Case {
        file: "01_unchecked_sendable.swift",
        errors: 0,
        missing: 0,
        probe: Probe::Text {
            kind: "attribute",
            text: "@unchecked",
        },
        count: 1,
        text: "@unchecked",
        after: "",
    },
    Case {
        file: "02_nonisolated_unsafe_static.swift",
        errors: 0,
        missing: 0,
        probe: Probe::Token {
            parent: "member_modifier",
            token: "unsafe",
        },
        count: 1,
        text: "nonisolated(unsafe)",
        after: "",
    },
    Case {
        file: "03_task_detached.swift",
        errors: 0,
        missing: 0,
        probe: Probe::Text {
            kind: "navigation_expression",
            text: "Task.detached",
        },
        count: 1,
        text: "Task.detached",
        after: "",
    },
    Case {
        file: "04_preconcurrency_import.swift",
        errors: 0,
        missing: 0,
        probe: Probe::Text {
            kind: "attribute",
            text: "@preconcurrency",
        },
        count: 1,
        text: "@preconcurrency",
        after: "",
    },
    Case {
        file: "05_actor_isolated_parameter.swift",
        errors: 0,
        missing: 0,
        probe: Probe::Token {
            parent: "parameter_modifier",
            token: "isolated",
        },
        count: 1,
        text: "isolated",
        after: "_ inventory: ",
    },
    Case {
        file: "06_global_actor.swift",
        errors: 0,
        missing: 0,
        probe: Probe::Text {
            kind: "attribute",
            text: "@MainActor",
        },
        count: 1,
        text: "@MainActor",
        after: "",
    },
    Case {
        file: "07_sending.swift",
        errors: 0,
        missing: 0,
        probe: Probe::Token {
            parent: "parameter_modifier",
            token: "sending",
        },
        count: 2,
        text: "sending",
        after: "",
    },
    Case {
        file: "08_nonisolated_nonsending.swift",
        errors: 0,
        missing: 0,
        probe: Probe::Token {
            parent: "member_modifier",
            token: "nonsending",
        },
        count: 1,
        text: "nonisolated(nonsending)",
        after: "",
    },
    Case {
        file: "09_concurrent.swift",
        errors: 0,
        missing: 0,
        probe: Probe::Text {
            kind: "attribute",
            text: "@concurrent",
        },
        count: 1,
        text: "@concurrent",
        after: "",
    },
    Case {
        file: "10_async_let.swift",
        errors: 0,
        missing: 0,
        probe: Probe::Token {
            parent: "property_declaration",
            token: "async",
        },
        count: 2,
        text: "async let width = loadWidth()",
        after: "",
    },
    Case {
        file: "11_task_group.swift",
        errors: 0,
        missing: 0,
        probe: Probe::Text {
            kind: "simple_identifier",
            text: "withTaskGroup",
        },
        count: 1,
        text: "withTaskGroup",
        after: "",
    },
    Case {
        file: "12_checked_continuation.swift",
        errors: 0,
        missing: 0,
        probe: Probe::Text {
            kind: "simple_identifier",
            text: "withCheckedContinuation",
        },
        count: 1,
        text: "withCheckedContinuation",
        after: "",
    },
    Case {
        file: "13_typed_throws.swift",
        errors: 0,
        missing: 0,
        probe: Probe::Kind("throws_clause"),
        count: 1,
        text: "throws(ParseFailure)",
        after: "",
    },
    Case {
        file: "14_syntax_error.swift",
        errors: 1,
        missing: 1,
        probe: Probe::Kind("ERROR"),
        count: 1,
        text: ")",
        after: "items.append(item)",
    },
    Case {
        file: "15_unicode_crlf.swift",
        errors: 0,
        missing: 0,
        probe: Probe::Text {
            kind: "navigation_expression",
            text: "🐶.όνομα",
        },
        count: 1,
        text: "🐶.όνομα",
        after: "",
    },
];

fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/swift/parser")
}

fn read_fixture(file: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    Ok(std::fs::read(fixture_dir().join(file))?)
}

fn parse(src: &[u8]) -> Result<Tree, Box<dyn Error>> {
    let mut parser = Parser::new();
    parser.set_language(&tree_sitter_swift::LANGUAGE.into())?;
    parser
        .parse(src, None)
        .ok_or_else(|| "tree-sitter returned no tree".into())
}

/// All nodes, named and anonymous, in pre-order (document order).
fn all_nodes(tree: &Tree) -> Vec<Node<'_>> {
    let mut out = Vec::new();
    let mut stack = vec![tree.root_node()];
    while let Some(node) = stack.pop() {
        out.push(node);
        let mut cursor = node.walk();
        let children: Vec<_> = node.children(&mut cursor).collect();
        stack.extend(children.into_iter().rev());
    }
    out
}

fn find_bytes(haystack: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if needle.is_empty() {
        return Some(from);
    }
    haystack
        .get(from..)?
        .windows(needle.len())
        .position(|w| w == needle)
        .map(|p| p + from)
}

/// Observed result for one fixture.
struct Observed {
    errors: usize,
    missing: usize,
    count: usize,
    text: Option<String>,
    range_ok: bool,
}

fn observe(case: &Case) -> Result<Observed, Box<dyn Error>> {
    let src = read_fixture(case.file)?;
    let tree = parse(&src)?;
    let nodes = all_nodes(&tree);

    let errors = nodes.iter().filter(|n| n.is_error()).count();
    let missing = nodes.iter().filter(|n| n.is_missing()).count();
    let matched: Vec<_> = nodes
        .iter()
        .filter(|n| case.probe.matches(**n, &src))
        .collect();
    let first = matched.first();

    let text = first
        .and_then(|n| src.get(n.byte_range()))
        .map(|b| String::from_utf8_lossy(b).into_owned());

    let range_ok = match first {
        Some(node) => {
            let anchor =
                find_bytes(&src, case.after.as_bytes(), 0).map(|start| start + case.after.len());
            let expected_start =
                anchor.and_then(|from| find_bytes(&src, case.text.as_bytes(), from));
            expected_start == Some(node.start_byte())
                && node.end_byte() == node.start_byte() + case.text.len()
        }
        None => false,
    };

    Ok(Observed {
        errors,
        missing,
        count: matched.len(),
        text,
        range_ok,
    })
}

#[test]
fn every_fixture_has_a_case() -> TestResult {
    let mut files: Vec<String> = std::fs::read_dir(fixture_dir())?
        .map(|entry| entry.map(|e| e.file_name().to_string_lossy().into_owned()))
        .collect::<Result<_, _>>()?;
    files.retain(|f| f.ends_with(".swift"));
    files.sort();
    let cases: Vec<String> = CASES.iter().map(|c| c.file.to_string()).collect();
    assert_eq!(files, cases);
    Ok(())
}

#[test]
fn parser_experiment_results() -> TestResult {
    let mut table = String::from(
        "| fixture | ERROR | MISSING | construct found by | matches | byte range |\n\
         | --- | --- | --- | --- | --- | --- |\n",
    );
    let mut failures = Vec::new();

    for case in CASES {
        let obs = observe(case)?;
        writeln!(
            table,
            "| {} | {} | {} | {} | {} | {} |",
            case.file,
            obs.errors,
            obs.missing,
            case.probe.describe(),
            obs.count,
            if obs.range_ok { "ok" } else { "WRONG" },
        )?;

        if obs.errors != case.errors || obs.missing != case.missing {
            failures.push(format!(
                "{}: expected {} ERROR / {} MISSING, got {} / {}",
                case.file, case.errors, case.missing, obs.errors, obs.missing
            ));
        }
        if obs.count != case.count {
            failures.push(format!(
                "{}: expected {} match(es) for {}, got {}",
                case.file,
                case.count,
                case.probe.describe(),
                obs.count
            ));
        }
        if obs.text.as_deref() != Some(case.text) {
            failures.push(format!(
                "{}: expected first match text {:?}, got {:?}",
                case.file, case.text, obs.text
            ));
        }
        if !obs.range_ok {
            failures.push(format!("{}: byte range of first match is wrong", case.file));
        }
    }

    println!("{table}");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    Ok(())
}

/// `@unchecked` is not nested in the conformance: the grammar attaches it to the class as
/// an `attribute`, immediately followed by the `inheritance_specifier` it modifies.
#[test]
fn unchecked_attribute_is_a_sibling_of_its_conformance() -> TestResult {
    let src = read_fixture("01_unchecked_sendable.swift")?;
    let tree = parse(&src)?;
    let nodes = all_nodes(&tree);
    let attribute = nodes
        .iter()
        .find(|n| n.kind() == "attribute")
        .ok_or("no attribute node")?;
    assert_eq!(
        attribute.parent().map(|p| p.kind()),
        Some("class_declaration")
    );
    let next = attribute.next_named_sibling().ok_or("no next sibling")?;
    assert_eq!(next.kind(), "inheritance_specifier");
    assert_eq!(src.get(next.byte_range()), Some("Sendable".as_bytes()));
    Ok(())
}

/// The error is local: recovery keeps the actor and the method, puts the stray `)` in an
/// ERROR node on the same line swiftc reports (line 6), and inserts the missing `}`.
#[test]
fn syntax_error_is_localised() -> TestResult {
    let src = read_fixture("14_syntax_error.swift")?;
    let tree = parse(&src)?;
    let nodes = all_nodes(&tree);

    let error = nodes.iter().find(|n| n.is_error()).ok_or("no ERROR node")?;
    assert_eq!(error.start_position().row + 1, 6);

    let missing = nodes
        .iter()
        .find(|n| n.is_missing())
        .ok_or("no MISSING node")?;
    assert_eq!(missing.kind(), "}");

    let actor = nodes.iter().find(|n| {
        Probe::Token {
            parent: "class_declaration",
            token: "actor",
        }
        .matches(**n, &src)
    });
    assert!(actor.is_some(), "actor declaration not recovered");
    assert!(nodes.iter().any(|n| n.kind() == "function_declaration"));
    Ok(())
}

/// CRLF counts as one line break and columns are UTF-8 byte offsets within the line.
#[test]
fn crlf_and_multibyte_positions() -> TestResult {
    let src = read_fixture("15_unicode_crlf.swift")?;
    assert!(
        find_bytes(&src, b"\r\n", 0).is_some(),
        "fixture lost its CRLF line endings (check .gitattributes)"
    );
    let tree = parse(&src)?;
    let nodes = all_nodes(&tree);
    let call = nodes
        .iter()
        .find(|n| {
            n.kind() == "navigation_expression"
                && src.get(n.byte_range()) == Some("🐶.όνομα".as_bytes())
        })
        .ok_or("navigation_expression not found")?;
    let position = call.start_position();
    // `let message = 挨拶(🐶.όνομα)` is line 11 (row 10). The prefix before the match is
    // `let message = ` (14 bytes) plus `挨拶(` (3 + 3 + 1 bytes) = 21 bytes.
    assert_eq!(position.row, 10);
    assert_eq!(position.column, 21);
    Ok(())
}
