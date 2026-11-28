//! `invarix scan`: deterministic syntax rules on files, directories or stdin.

use std::io::Read;
use std::path::PathBuf;

use clap::{Args, ValueEnum};
use invarix_core::{Finding, Language, Severity, Source};
use invarix_swift::Scanner;

use crate::error::CliError;
use crate::output::{self, Format};
use crate::workspace::Workspace;

/// Arguments of `invarix scan`.
#[derive(Debug, Args)]
pub struct ScanArgs {
    /// Swift files or directories to scan (must be inside the current directory).
    #[arg(required_unless_present = "stdin", conflicts_with = "stdin")]
    paths: Vec<PathBuf>,

    /// Read the source from standard input instead of files.
    #[arg(long, requires = "language")]
    stdin: bool,

    /// Language of the stdin input.
    #[arg(long, value_enum, requires = "stdin")]
    language: Option<LanguageArg>,

    /// Output format.
    #[arg(long, value_enum, default_value_t = Format::Text)]
    format: Format,

    /// Exit with 1 if any finding has at least this severity.
    #[arg(long, value_enum, default_value_t = FailOn::Warning)]
    fail_on: FailOn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum LanguageArg {
    Swift,
}

impl From<LanguageArg> for Language {
    fn from(arg: LanguageArg) -> Self {
        match arg {
            LanguageArg::Swift => Language::Swift,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum FailOn {
    Error,
    Warning,
    Info,
}

impl From<FailOn> for Severity {
    fn from(arg: FailOn) -> Self {
        match arg {
            FailOn::Error => Severity::Error,
            FailOn::Warning => Severity::Warning,
            FailOn::Info => Severity::Info,
        }
    }
}

/// Result of a successful scan.
pub struct Outcome {
    failed: bool,
}

impl Outcome {
    /// 1 if a finding reached `--fail-on`, else 0.
    pub fn exit_code(&self) -> u8 {
        u8::from(self.failed)
    }
}

/// Runs the scan and writes findings to stdout and a summary to stderr.
pub fn run(args: &ScanArgs) -> Result<Outcome, CliError> {
    let mut scanner =
        Scanner::new().map_err(|e| CliError::internal("cannot start the Swift parser", e))?;
    let sources = if args.stdin {
        let language = args.language.map_or(Language::Swift, Language::from);
        vec![read_stdin(language)?]
    } else {
        read_files(&args.paths)?
    };

    let mut findings: Vec<Finding> = Vec::new();
    for source in &sources {
        let found = scanner
            .scan(source)
            .map_err(|e| CliError::internal(&format!("cannot scan `{}`", display(source)), e))?;
        findings.extend(found);
    }

    let mut stdout = std::io::stdout().lock();
    output::write(&mut stdout, args.format, &findings)
        .map_err(|e| CliError::internal("cannot write output", e))?;
    let scanned = if args.stdin {
        "stdin".to_owned()
    } else {
        plural(sources.len(), "file")
    };
    eprintln!("invarix: {}", summary(&scanned, &findings));

    let threshold = Severity::from(args.fail_on);
    Ok(Outcome {
        failed: findings.iter().any(|f| f.severity >= threshold),
    })
}

fn read_stdin(language: Language) -> Result<Source, CliError> {
    let mut bytes = Vec::new();
    std::io::stdin()
        .read_to_end(&mut bytes)
        .map_err(|e| CliError::usage(format!("cannot read stdin: {e}")))?;
    let text = String::from_utf8(bytes).map_err(|_| CliError::usage("stdin is not valid UTF-8"))?;
    Ok(Source::from_stdin(language, text))
}

fn read_files(paths: &[PathBuf]) -> Result<Vec<Source>, CliError> {
    let workspace = Workspace::current()?;
    workspace
        .swift_files(paths)?
        .into_iter()
        .map(|file| {
            let bytes = std::fs::read(&file.absolute)
                .map_err(|e| CliError::usage(format!("cannot read `{}`: {e}", file.relative)))?;
            let text = String::from_utf8(bytes)
                .map_err(|_| CliError::usage(format!("`{}` is not valid UTF-8", file.relative)))?;
            Ok(Source::from_file(&file.relative, Language::Swift, text))
        })
        .collect()
}

fn display(source: &Source) -> &str {
    source.path().unwrap_or(output::STDIN_DISPLAY)
}

fn plural(n: usize, word: &str) -> String {
    format!("{n} {word}{}", if n == 1 { "" } else { "s" })
}

/// One stderr line, e.g. `scanned 2 files, 1 finding (0 errors, 1 warning, 0 info)`.
fn summary(scanned: &str, findings: &[Finding]) -> String {
    let count = |severity| findings.iter().filter(|f| f.severity == severity).count();
    format!(
        "scanned {scanned}, {} ({}, {}, {} info)",
        plural(findings.len(), "finding"),
        plural(count(Severity::Error), "error"),
        plural(count(Severity::Warning), "warning"),
        count(Severity::Info),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_pluralises() {
        assert_eq!(
            summary("1 file", &[]),
            "scanned 1 file, 0 findings (0 errors, 0 warnings, 0 info)"
        );
    }
}
