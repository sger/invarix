//! Sources: one unit of input (a file or stdin) and its stable identity.

use std::fmt;

use serde::Serialize;

/// Programming language of a [`Source`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    /// Swift source code.
    Swift,
}

/// Where a [`Source`] came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Origin {
    /// A file inside the workspace.
    File,
    /// Standard input.
    Stdin,
}

/// Content fingerprint: 64-bit FNV-1a of the source bytes.
///
/// Deterministic across platforms and Rust versions (unlike `DefaultHasher`).
/// It is **not** cryptographic: use it for identity and change detection only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Fingerprint(u64);

impl Fingerprint {
    const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;

    /// Fingerprint of `bytes`.
    pub fn of(bytes: &[u8]) -> Self {
        let hash = bytes.iter().fold(Self::OFFSET_BASIS, |hash, &byte| {
            (hash ^ u64::from(byte)).wrapping_mul(Self::PRIME)
        });
        Self(hash)
    }

    /// The raw 64-bit value.
    pub fn value(self) -> u64 {
        self.0
    }
}

impl fmt::Display for Fingerprint {
    /// Sixteen lowercase hex digits.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:016x}", self.0)
    }
}

/// Stable identifier of a [`Source`].
///
/// For files it is the workspace-relative path with `/` separators; for stdin it is
/// `stdin:<fingerprint>`. Equal input always yields an equal id.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct SourceId(String);

impl SourceId {
    /// Id for a file. `relative_path` must be workspace-relative and use `/` separators;
    /// the caller (which resolved and checked the path) is responsible for that.
    pub fn for_file(relative_path: &str) -> Self {
        Self(relative_path.to_owned())
    }

    /// Id for content read from stdin.
    pub fn for_stdin(fingerprint: Fingerprint) -> Self {
        Self(format!("stdin:{fingerprint}"))
    }

    /// The id as a string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SourceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// One unit of input: its identity, language, origin and UTF-8 contents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    id: SourceId,
    path: Option<String>,
    language: Language,
    origin: Origin,
    text: String,
    fingerprint: Fingerprint,
}

impl Source {
    /// A file source. `relative_path` must be workspace-relative with `/` separators.
    pub fn from_file(relative_path: &str, language: Language, text: String) -> Self {
        let fingerprint = Fingerprint::of(text.as_bytes());
        Self {
            id: SourceId::for_file(relative_path),
            path: Some(relative_path.to_owned()),
            language,
            origin: Origin::File,
            text,
            fingerprint,
        }
    }

    /// A source read from stdin. It has no path; its id derives from the fingerprint.
    pub fn from_stdin(language: Language, text: String) -> Self {
        let fingerprint = Fingerprint::of(text.as_bytes());
        Self {
            id: SourceId::for_stdin(fingerprint),
            path: None,
            language,
            origin: Origin::Stdin,
            text,
            fingerprint,
        }
    }

    /// Stable id.
    pub fn id(&self) -> &SourceId {
        &self.id
    }

    /// Workspace-relative path, or `None` for stdin.
    pub fn path(&self) -> Option<&str> {
        self.path.as_deref()
    }

    /// Language of the contents.
    pub fn language(&self) -> Language {
        self.language
    }

    /// Where the source came from.
    pub fn origin(&self) -> Origin {
        self.origin
    }

    /// The contents.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Fingerprint of the contents.
    pub fn fingerprint(&self) -> Fingerprint {
        self.fingerprint
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fnv1a_matches_reference_vectors() {
        // Published FNV-1a 64-bit test vectors.
        assert_eq!(Fingerprint::of(b"").value(), 0xcbf2_9ce4_8422_2325);
        assert_eq!(Fingerprint::of(b"a").value(), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(Fingerprint::of(b"foobar").value(), 0x8594_4171_f739_67e8);
    }

    #[test]
    fn fingerprint_displays_as_sixteen_hex_digits() {
        assert_eq!(Fingerprint::of(b"").to_string(), "cbf29ce484222325");
    }

    #[test]
    fn file_source_uses_relative_path_as_id() {
        let source = Source::from_file("Sources/App/Counter.swift", Language::Swift, "x".into());
        assert_eq!(source.id().as_str(), "Sources/App/Counter.swift");
        assert_eq!(source.path(), Some("Sources/App/Counter.swift"));
        assert_eq!(source.origin(), Origin::File);
    }

    #[test]
    fn stdin_source_id_is_stable_and_content_derived() {
        let a = Source::from_stdin(Language::Swift, "let x = 1\n".into());
        let b = Source::from_stdin(Language::Swift, "let x = 1\n".into());
        let c = Source::from_stdin(Language::Swift, "let x = 2\n".into());
        assert_eq!(a.id(), b.id());
        assert_ne!(a.id(), c.id());
        assert!(a.id().as_str().starts_with("stdin:"));
        assert_eq!(a.path(), None);
        assert_eq!(a.origin(), Origin::Stdin);
    }
}
