//! `invarix scan` end to end: exit codes, stdin, stdout/stderr separation, and insta
//! snapshots of the text and JSON output.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::Output;

use assert_cmd::Command;

type TestResult = Result<(), Box<dyn Error>>;

/// The goal input (identical to `fixtures/swift/scan/Counter.swift`).
const COUNTER: &str = "final class Counter: @unchecked Sendable {\n    private var count = 0\n    func increment() { count += 1 }\n}\n";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `invarix` running in `dir` (relative to the repository root).
fn invarix(dir: &str) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_invarix"));
    cmd.current_dir(repo().join(dir));
    cmd
}

fn stdout(output: &Output) -> Result<String, Box<dyn Error>> {
    Ok(String::from_utf8(output.stdout.clone())?)
}

fn stderr(output: &Output) -> Result<String, Box<dyn Error>> {
    Ok(String::from_utf8(output.stderr.clone())?)
}

#[test]
fn counter_file_is_reported_and_exits_1() -> TestResult {
    let output = invarix("fixtures/swift/scan")
        .args(["scan", "Counter.swift"])
        .output()?;
    assert_eq!(output.status.code(), Some(1));
    let out = stdout(&output)?;
    assert!(out.starts_with("Counter.swift:1:22: warning: [IX-SW-001] "));
    insta::assert_snapshot!("counter_text", out);
    // Logs only on stderr.
    assert_eq!(
        stderr(&output)?,
        "invarix: scanned 1 file, 1 finding (0 errors, 1 warning, 0 info)\n"
    );
    Ok(())
}

#[test]
fn counter_file_json() -> TestResult {
    let output = invarix("fixtures/swift/scan")
        .args(["scan", "Counter.swift", "--format", "json"])
        .output()?;
    assert_eq!(output.status.code(), Some(1));
    let out = stdout(&output)?;
    let json: serde_json::Value = serde_json::from_str(&out)?;
    assert_eq!(json["schema_version"], 1);
    assert_eq!(json["findings"][0]["schema_version"], 1);
    assert_eq!(json["findings"][0]["class"], "pattern");
    insta::assert_snapshot!("counter_json", out);
    Ok(())
}

#[test]
fn counter_on_stdin() -> TestResult {
    let output = invarix("fixtures/swift/scan")
        .args(["scan", "--stdin", "--language", "swift"])
        .write_stdin(COUNTER)
        .output()?;
    assert_eq!(output.status.code(), Some(1));
    let out = stdout(&output)?;
    assert!(out.starts_with("<stdin>:1:22: warning: [IX-SW-001] "));
    insta::assert_snapshot!("stdin_text", out);
    assert!(stderr(&output)?.contains("scanned stdin, 1 finding"));
    Ok(())
}

#[test]
fn counter_on_stdin_json() -> TestResult {
    let output = invarix("fixtures/swift/scan")
        .args(["scan", "--stdin", "--language", "swift", "--format", "json"])
        .write_stdin(COUNTER)
        .output()?;
    assert_eq!(output.status.code(), Some(1));
    let out = stdout(&output)?;
    let json: serde_json::Value = serde_json::from_str(&out)?;
    assert!(json["findings"][0]["path"].is_null());
    let id = json["findings"][0]["source_id"]
        .as_str()
        .ok_or("no source_id")?;
    assert!(id.starts_with("stdin:"));
    insta::assert_snapshot!("stdin_json", out);
    Ok(())
}

#[test]
fn file_and_stdin_report_the_same_position() -> TestResult {
    let file = invarix("fixtures/swift/scan")
        .args(["scan", "Counter.swift"])
        .output()?;
    let piped = invarix("fixtures/swift/scan")
        .args(["scan", "--stdin", "--language", "swift"])
        .write_stdin(COUNTER)
        .output()?;
    let file_out = stdout(&file)?;
    let piped_out = stdout(&piped)?;
    assert_eq!(
        file_out.strip_prefix("Counter.swift"),
        piped_out.strip_prefix("<stdin>")
    );
    Ok(())
}

#[test]
fn fixture_directory_text() -> TestResult {
    let output = invarix(".")
        .args(["scan", "fixtures/swift/rules/ix-sw-001"])
        .output()?;
    assert_eq!(output.status.code(), Some(1));
    insta::assert_snapshot!("ix_sw_001_dir_text", stdout(&output)?);
    assert!(stderr(&output)?.contains("scanned 4 files, 8 findings"));
    Ok(())
}

#[test]
fn clean_file_exits_0_with_empty_stdout() -> TestResult {
    let output = invarix(".")
        .args(["scan", "fixtures/swift/rules/ix-sw-001/negative.swift"])
        .output()?;
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output)?, "");
    Ok(())
}

#[test]
fn fail_on_controls_exit_code() -> TestResult {
    // A warning is below `--fail-on error`: still reported, but exit 0.
    let output = invarix("fixtures/swift/scan")
        .args(["scan", "Counter.swift", "--fail-on", "error"])
        .output()?;
    assert_eq!(output.status.code(), Some(0));
    assert!(stdout(&output)?.contains("[IX-SW-001]"));

    // The malformed fixture's IX-SW-000 is info: `--fail-on info` counts it.
    let src = "struct S {\n    var x = 0\n";
    let info_only = invarix(".")
        .args([
            "scan",
            "--stdin",
            "--language",
            "swift",
            "--fail-on",
            "info",
        ])
        .write_stdin(src)
        .output()?;
    assert_eq!(info_only.status.code(), Some(1));
    let default = invarix(".")
        .args(["scan", "--stdin", "--language", "swift"])
        .write_stdin(src)
        .output()?;
    assert_eq!(default.status.code(), Some(0));
    assert!(stdout(&default)?.contains("info: [IX-SW-000]"));
    Ok(())
}

#[test]
fn usage_errors_exit_2() -> TestResult {
    let cases: &[(&str, &[&str])] = &[
        (".", &["scan"]),
        (".", &["scan", "--stdin"]),
        (
            ".",
            &["scan", "--stdin", "--language", "swift", "Cargo.toml"],
        ),
        (".", &["scan", "--language", "swift", "Cargo.toml"]),
        (".", &["scan", "--format", "xml", "fixtures"]),
        (".", &["scan", "no/such/file.swift"]),
        (".", &["scan", "Cargo.toml"]),
        (
            "fixtures/swift/scan",
            &["scan", "../rules/ix-sw-001/positive.swift"],
        ),
    ];
    for (dir, args) in cases {
        let output = invarix(dir).args(*args).output()?;
        assert_eq!(output.status.code(), Some(2), "{args:?} in {dir}");
        assert_eq!(stdout(&output)?, "", "{args:?}: stdout must stay empty");
        assert!(!stderr(&output)?.is_empty(), "{args:?}: error on stderr");
    }
    Ok(())
}

#[test]
fn path_outside_workspace_is_rejected() -> TestResult {
    let output = invarix("fixtures/swift/scan")
        .args(["scan", "../rules/ix-sw-001/positive.swift"])
        .output()?;
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output)?.contains("is outside the workspace root"));
    Ok(())
}

#[test]
fn invalid_utf8_on_stdin_exits_2() -> TestResult {
    let output = invarix(".")
        .args(["scan", "--stdin", "--language", "swift"])
        .write_stdin(vec![0x66, 0x6f, 0xff, 0x6f])
        .output()?;
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output)?.contains("not valid UTF-8"));
    Ok(())
}
