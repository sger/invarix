//! Generic core of Invarix.
//!
//! This crate holds the language-agnostic data model (see "Core data model" in
//! `docs/DESIGN.md`): [`Source`], [`LineIndex`] and [`Finding`]. It must never depend on
//! `invarix-swift` or `invarix-migrate`; `scripts/check-deps.sh` enforces that. It stays
//! synchronous and has no network access.
//!
//! Internal coordinates are UTF-8 byte offsets. [`LineIndex`] converts them to 1-based
//! lines and columns (UTF-8 bytes and UTF-16 code units).

pub mod finding;
pub mod line_index;
pub mod source;

pub use finding::{
    Capability, Confidence, FINDING_SCHEMA_VERSION, Finding, FindingClass, Reference, Severity,
};
pub use line_index::{LineIndex, OffsetError, Position, Span};
pub use source::{Fingerprint, Language, Origin, Source, SourceId};
