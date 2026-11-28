//! Workspace root and path resolution (AGENTS.md rule 8, DESIGN.md "Security").
//!
//! The workspace root is the canonicalised current directory (no `invarix.toml` yet).
//! Every path is canonicalised (symbolic links resolved) and must stay inside the root.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::error::CliError;

/// A Swift file to scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceFile {
    /// Canonical absolute path.
    pub absolute: PathBuf,
    /// Workspace-relative path with `/` separators (used as `SourceId` and in output).
    pub relative: String,
}

/// The workspace root.
pub struct Workspace {
    root: PathBuf,
}

impl Workspace {
    /// The canonicalised current directory.
    pub fn current() -> Result<Self, CliError> {
        let cwd = std::env::current_dir()
            .map_err(|e| CliError::internal("cannot read the current directory", e))?;
        Self::at(&cwd)
    }

    /// A workspace rooted at `dir` (canonicalised).
    pub fn at(dir: &Path) -> Result<Self, CliError> {
        let root = dir
            .canonicalize()
            .map_err(|e| CliError::internal("cannot resolve the workspace root", e))?;
        Ok(Self { root })
    }

    /// Resolves path arguments to sorted, de-duplicated Swift files inside the root.
    ///
    /// Files must end in `.swift`. Directories are walked recursively; hidden
    /// directories (including `.build`) and symlinked directories are skipped, and
    /// symlinked files are kept only if their target is inside the root.
    pub fn swift_files(&self, args: &[PathBuf]) -> Result<Vec<WorkspaceFile>, CliError> {
        let mut files = BTreeMap::new();
        for arg in args {
            let canonical =
                self.root.join(arg).canonicalize().map_err(|e| {
                    CliError::usage(format!("cannot access `{}`: {e}", arg.display()))
                })?;
            if !canonical.starts_with(&self.root) {
                return Err(CliError::usage(format!(
                    "`{}` is outside the workspace root `{}`",
                    arg.display(),
                    self.root.display()
                )));
            }
            if canonical.is_dir() {
                self.walk(&canonical, &mut files)?;
            } else if canonical.is_file() {
                if !is_swift(&canonical) {
                    return Err(CliError::usage(format!(
                        "`{}` is not a .swift file",
                        arg.display()
                    )));
                }
                self.insert(canonical, &mut files);
            } else {
                return Err(CliError::usage(format!(
                    "`{}` is not a file or directory",
                    arg.display()
                )));
            }
        }
        Ok(files
            .into_iter()
            .map(|(relative, absolute)| WorkspaceFile { absolute, relative })
            .collect())
    }

    fn walk(&self, dir: &Path, files: &mut BTreeMap<String, PathBuf>) -> Result<(), CliError> {
        let read_error = |e| CliError::usage(format!("cannot read `{}`: {e}", dir.display()));
        let mut entries = fs::read_dir(dir)
            .map_err(read_error)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(read_error)?;
        entries.sort_by_key(|entry| entry.file_name());

        for entry in entries {
            let path = entry.path();
            let file_type = entry.file_type().map_err(read_error)?;
            if file_type.is_dir() {
                if !entry.file_name().to_string_lossy().starts_with('.') {
                    self.walk(&path, files)?;
                }
            } else if file_type.is_file() {
                if is_swift(&path) {
                    self.insert(path, files);
                }
            } else if file_type.is_symlink() && is_swift(&path) {
                match path.canonicalize() {
                    Ok(target) if target.is_file() && target.starts_with(&self.root) => {
                        self.insert(target, files);
                    }
                    _ => eprintln!(
                        "invarix: skipping `{}`: symbolic link outside the workspace or broken",
                        self.relative(&path)
                    ),
                }
            }
        }
        Ok(())
    }

    fn insert(&self, absolute: PathBuf, files: &mut BTreeMap<String, PathBuf>) {
        files.insert(self.relative(&absolute), absolute);
    }

    /// Workspace-relative path with `/` separators.
    fn relative(&self, path: &Path) -> String {
        let relative = path.strip_prefix(&self.root).unwrap_or(path);
        relative
            .components()
            .filter_map(|c| match c {
                Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("/")
    }
}

fn is_swift(path: &Path) -> bool {
    path.extension().is_some_and(|ext| ext == "swift")
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn repo() -> Result<Workspace, CliError> {
        Workspace::at(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
    }

    fn relatives(files: &[WorkspaceFile]) -> Vec<&str> {
        files.iter().map(|f| f.relative.as_str()).collect()
    }

    #[test]
    fn walks_directories_sorted_and_deduplicated() -> TestResult {
        let ws = repo()?;
        let files = ws.swift_files(&[
            PathBuf::from("fixtures/swift/rules/ix-sw-001"),
            PathBuf::from("fixtures/swift/rules/ix-sw-001/positive.swift"),
        ])?;
        assert_eq!(
            relatives(&files),
            vec![
                "fixtures/swift/rules/ix-sw-001/legitimate_use.swift",
                "fixtures/swift/rules/ix-sw-001/malformed.swift",
                "fixtures/swift/rules/ix-sw-001/negative.swift",
                "fixtures/swift/rules/ix-sw-001/positive.swift",
            ]
        );
        Ok(())
    }

    #[test]
    fn rejects_paths_outside_the_root() -> TestResult {
        let ws = Workspace::at(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/swift/scan"),
        )?;
        let err = ws
            .swift_files(&[PathBuf::from("../rules/ix-sw-001/positive.swift")])
            .err()
            .ok_or("expected an error")?;
        assert_eq!(err.exit_code(), 2);
        assert!(err.to_string().contains("outside the workspace root"));
        Ok(())
    }

    #[test]
    fn rejects_missing_and_non_swift_files() -> TestResult {
        let ws = repo()?;
        let missing = ws.swift_files(&[PathBuf::from("no/such/file.swift")]);
        assert_eq!(missing.err().map(|e| e.exit_code()), Some(2));
        let not_swift = ws.swift_files(&[PathBuf::from("Cargo.toml")]);
        let err = not_swift.err().ok_or("expected an error")?;
        assert!(err.to_string().contains("not a .swift file"));
        Ok(())
    }
}
