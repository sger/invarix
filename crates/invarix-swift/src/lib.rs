//! Swift application of Invarix: syntax rules and compiler diagnostics for Swift 6
//! concurrency migration.
//!
//! Empty in milestone M0.1; scanning arrives in M1. This crate stays synchronous and has
//! no network access.

// Declared now so the crate graph matches docs/DESIGN.md; real use arrives in M1.
// Remove this line once the crate uses `invarix_core` items.
use invarix_core as _;
