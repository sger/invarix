//! Rendering findings: text (`path:line:col: severity: [rule] message`) and JSON.

use std::io::Write;

use clap::ValueEnum;
use invarix_core::Finding;
use serde::Serialize;

/// Version of the `--format json` envelope.
pub const REPORT_SCHEMA_VERSION: u32 = 1;

/// Shown instead of a path for findings in stdin input.
pub const STDIN_DISPLAY: &str = "<stdin>";

/// Output format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Format {
    /// One line per finding: `path:line:col: severity: [rule] message`.
    Text,
    /// Versioned JSON object with all finding fields.
    Json,
}

#[derive(Serialize)]
struct Report<'a> {
    schema_version: u32,
    findings: &'a [Finding],
}

/// Writes `findings` to `out` in `format`.
pub fn write(out: &mut impl Write, format: Format, findings: &[Finding]) -> anyhow::Result<()> {
    match format {
        Format::Text => {
            for f in findings {
                writeln!(
                    out,
                    "{}:{}:{}: {}: [{}] {}",
                    f.path.as_deref().unwrap_or(STDIN_DISPLAY),
                    f.range.start.line,
                    f.range.start.column,
                    f.severity,
                    f.rule_id,
                    f.message
                )?;
            }
        }
        Format::Json => {
            let report = Report {
                schema_version: REPORT_SCHEMA_VERSION,
                findings,
            };
            serde_json::to_writer_pretty(&mut *out, &report)?;
            writeln!(out)?;
        }
    }
    out.flush()?;
    Ok(())
}
