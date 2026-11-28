//! Generic core of Invarix.
//!
//! This crate holds the language-agnostic data model (see "Core data model" in
//! `docs/DESIGN.md`). It must never depend on `invarix-swift` or `invarix-migrate`;
//! `scripts/check-deps.sh` enforces that. It stays synchronous and has no network access.

pub mod finding;

pub use finding::Finding;
