//! IX-SW-001 on its fixtures in `fixtures/swift/rules/ix-sw-001/`.
//!
//! Plain assertions pin counts, positions and evidence; insta snapshots pin the full
//! rendered findings (message, class, confidence, references).

use std::error::Error;
use std::fmt::Write as _;
use std::path::Path;

use invarix_core::{Finding, FindingClass, Language, Severity, Source};
use invarix_swift::{PARTIAL_ANALYSIS_ID, Scanner};

type TestResult = Result<(), Box<dyn Error>>;

const RULE: &str = "IX-SW-001";

fn scan_fixture(file: &str) -> Result<Vec<Finding>, Box<dyn Error>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/swift/rules/ix-sw-001")
        .join(file);
    let text = std::fs::read_to_string(path)?;
    let source = Source::from_file(
        &format!("fixtures/swift/rules/ix-sw-001/{file}"),
        Language::Swift,
        text,
    );
    Ok(Scanner::new()?.scan(&source)?)
}

fn of_rule<'a>(findings: &'a [Finding], rule: &str) -> Vec<&'a Finding> {
    findings.iter().filter(|f| f.rule_id == rule).collect()
}

/// `line:col` of each finding.
fn locations(findings: &[&Finding]) -> Vec<(usize, usize)> {
    findings
        .iter()
        .map(|f| (f.range.start.line, f.range.start.column))
        .collect()
}

fn render(findings: &[Finding]) -> Result<String, std::fmt::Error> {
    let mut out = String::new();
    for f in findings {
        writeln!(
            out,
            "{}:{}-{}:{} {} [{}] class={:?} confidence={:?}",
            f.range.start.line,
            f.range.start.column,
            f.range.end.line,
            f.range.end.column,
            f.severity,
            f.rule_id,
            f.class,
            f.confidence,
        )?;
        writeln!(out, "  evidence: {:?}", f.evidence)?;
        writeln!(out, "  message: {}", f.message)?;
        for r in &f.references {
            writeln!(out, "  reference: {} <{}>", r.id, r.url)?;
        }
    }
    Ok(out)
}

#[test]
fn positive_reports_every_unchecked_conformance() -> TestResult {
    let findings = scan_fixture("positive.swift")?;
    let hits = of_rule(&findings, RULE);
    assert_eq!(
        locations(&hits),
        vec![(4, 22), (9, 20), (17, 21), (19, 47), (23, 24)]
    );
    let evidence: Vec<&str> = hits.iter().map(|f| f.evidence.as_str()).collect();
    assert_eq!(
        evidence,
        vec![
            "@unchecked Sendable",
            "@unchecked Sendable",
            "@unchecked Sendable",
            "@unchecked Swift.Sendable",
            "@unchecked Sendable",
        ]
    );
    for (finding, name) in hits
        .iter()
        .zip(["Counter", "Box", "Registry", "Session", "Handle"])
    {
        assert!(
            finding.message.starts_with(&format!("`{name}` is marked")),
            "{}",
            finding.message
        );
    }
    assert_eq!(findings.len(), hits.len(), "no other findings expected");
    Ok(())
}

#[test]
fn negative_reports_nothing() -> TestResult {
    assert!(scan_fixture("negative.swift")?.is_empty());
    Ok(())
}

#[test]
fn legitimate_use_is_still_a_pattern_finding() -> TestResult {
    let findings = scan_fixture("legitimate_use.swift")?;
    let hits = of_rule(&findings, RULE);
    assert_eq!(locations(&hits), vec![(6, 29)]);
    let finding = hits.first().ok_or("no finding")?;
    // Honest findings: a syntax match is never presented as a confirmed violation.
    assert_eq!(finding.class, FindingClass::Pattern);
    assert_eq!(finding.severity, Severity::Warning);
    assert!(
        finding
            .message
            .contains("responsibility for thread safety moves")
    );
    assert!(finding.message.contains("not proof of a data race"));
    Ok(())
}

#[test]
fn malformed_reports_conformance_and_partial_analysis_without_panicking() -> TestResult {
    let findings = scan_fixture("malformed.swift")?;
    let hits = of_rule(&findings, RULE);
    assert_eq!(locations(&hits), vec![(3, 22)]);
    let first = hits.first().ok_or("no finding")?;
    assert!(first.message.starts_with("`Counter` is marked"));
    assert_eq!(of_rule(&findings, PARTIAL_ANALYSIS_ID).len(), 1);
    Ok(())
}

#[test]
fn reference_is_the_swift_migration_guide() -> TestResult {
    let findings = scan_fixture("legitimate_use.swift")?;
    let finding = findings.first().ok_or("no finding")?;
    let urls: Vec<&str> = finding.references.iter().map(|r| r.url.as_str()).collect();
    assert_eq!(
        urls,
        vec![
            "https://www.swift.org/migration/documentation/swift-6-concurrency-migration-guide/commonproblems/#Manual-Synchronization"
        ]
    );
    Ok(())
}

#[test]
fn snapshot_positive() -> TestResult {
    insta::assert_snapshot!("positive", render(&scan_fixture("positive.swift")?)?);
    Ok(())
}

#[test]
fn snapshot_negative() -> TestResult {
    insta::assert_snapshot!("negative", render(&scan_fixture("negative.swift")?)?);
    Ok(())
}

#[test]
fn snapshot_legitimate_use() -> TestResult {
    insta::assert_snapshot!(
        "legitimate_use",
        render(&scan_fixture("legitimate_use.swift")?)?
    );
    Ok(())
}

#[test]
fn snapshot_malformed() -> TestResult {
    insta::assert_snapshot!("malformed", render(&scan_fixture("malformed.swift")?)?);
    Ok(())
}
