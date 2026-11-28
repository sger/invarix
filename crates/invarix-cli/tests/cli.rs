//! End-to-end tests of the `invarix` binary.

use std::error::Error;
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_invarix");

#[test]
fn version_prints_binary_name_and_version() -> Result<(), Box<dyn Error>> {
    let output = Command::new(BIN).arg("--version").output()?;
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout)?;
    assert_eq!(
        stdout.trim_end(),
        format!("invarix {}", env!("CARGO_PKG_VERSION"))
    );
    Ok(())
}

#[test]
fn help_succeeds_and_shows_usage() -> Result<(), Box<dyn Error>> {
    let output = Command::new(BIN).arg("--help").output()?;
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout)?;
    assert!(
        stdout.contains("Usage: invarix"),
        "unexpected help: {stdout}"
    );
    Ok(())
}

#[test]
fn no_arguments_is_a_usage_error() -> Result<(), Box<dyn Error>> {
    let output = Command::new(BIN).output()?;
    assert_eq!(output.status.code(), Some(2));
    Ok(())
}
