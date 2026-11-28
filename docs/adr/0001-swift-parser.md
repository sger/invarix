# 0001 — Swift parser for syntax rules

- **Status:** Accepted
- **Date:** 2026-11-28

## Context

`invarix scan` runs syntax rules (IX-SW-001…005, see "Deterministic engine" in
`docs/DESIGN.md`) without a model or the compiler. DESIGN.md picks Tree-sitter only if an
experiment shows it handles modern Swift concurrency syntax. Otherwise the fallback is a small
SwiftSyntax helper binary. Milestone M0.2 is that experiment.

**Method.**

- **Fixtures.** 15 original fixtures in `fixtures/swift/parser/`, one construct per file,
  written from the public Swift documentation and evolution proposals: 13 concurrency or
  typed-throws constructs, 1 deliberately malformed file, and 1 file with emoji, Greek and
  Japanese identifiers and CRLF line endings. `.gitattributes` keeps the CRLF bytes as they
  are.
- **Reference.** `scripts/swiftc-parse-fixtures.sh` runs `swiftc -parse` on every fixture.
  This checks syntax only, with no type checking and no import resolution.
- **Experiment.** `crates/invarix-swift/tests/parser_experiment.rs`, behind the Cargo feature
  `parser-experiment`, parses every fixture with Tree-sitter. For each file it records:
  1. the number of ERROR and MISSING nodes;
  2. whether the key construct can be found, and how:
     - a dedicated node kind,
     - a keyword token inside a modifier or declaration node, or
     - a generic node plus a text match;
  3. whether the byte range of the matched node equals an independent byte search of the
     source.

  The observed results are recorded as expectations, so a grammar upgrade that changes any of
  them fails the test.

**Environment.**

- `swift --version`: `swift-driver version: 1.168.6 Apple Swift version 6.4.2
  (swiftlang-6.4.2.1.9 clang-2100.4.1.1)`, `Target: arm64-apple-macosx27.2.0`.
- rustc 1.100.0. Workspace `rust-version` 1.85.
- Crates: `tree-sitter` 0.26.13 (MIT) and `tree-sitter-swift` 0.7.4 (MIT, grammar by
  alex-pinkus).
  - We pin `tree-sitter` to 0.26: 0.27.2 is the latest, but it requires Rust 1.90.
  - New transitive packages: `tree-sitter-language` 0.1.7 (MIT), `regex` and `regex-syntax`,
    `streaming-iterator`, `cc`, `serde_json`, and a few small helpers. All are licensed MIT,
    Apache-2.0, Unlicense or Zlib.
  - The grammar is C code compiled with `cc`, so a C compiler is needed at build time.

**Reproduce.**

```bash
./scripts/swiftc-parse-fixtures.sh
cargo test -p invarix-swift --features parser-experiment --test parser_experiment -- --nocapture
```

### Results

| Fixture | swiftc -parse | Tree-sitter | Notes |
| --- | --- | --- | --- |
| 01_unchecked_sendable | ok | clean; found; range ok | Generic `attribute` `@unchecked`. It is a child of `class_declaration`, immediately followed by `inheritance_specifier` `Sendable`, and is **not nested in the conformance**. |
| 02_nonisolated_unsafe_static | ok | clean; found; range ok | `member_modifier` with keyword tokens `nonisolated` and `unsafe`. `static` is a separate `property_modifier`. |
| 03_task_detached | ok | clean; found; range ok | Generic `navigation_expression` `Task.detached`, the callee of a `call_expression`. |
| 04_preconcurrency_import | ok | clean; found; range ok | Generic `attribute` `@preconcurrency` inside the `modifiers` of `import_declaration`. |
| 05_actor_isolated_parameter | ok | clean; found; range ok | `parameter_modifier` with keyword `isolated`. Actors are `class_declaration` nodes with an `actor` keyword token. |
| 06_global_actor | ok | clean; found; range ok | Generic `attribute` (`@MainActor`, `@globalActor`, `@StorageActor`). A custom global actor can only be recognised by its name. |
| 07_sending | ok | clean; found (2); range ok | `parameter_modifier` with keyword `sending`, found both on the parameter and on the result. |
| 08_nonisolated_nonsending | ok | clean; found; range ok | `member_modifier` with keyword tokens `nonisolated` and `nonsending`. |
| 09_concurrent | ok | clean; found; range ok | Generic `attribute` `@concurrent`. |
| 10_async_let | ok | clean; found (2); range ok | `property_declaration` with an `async` keyword token. |
| 11_task_group | ok | clean; found; range ok | Generic `simple_identifier` `withTaskGroup`, the callee. |
| 12_checked_continuation | ok | clean; found; range ok | Generic `simple_identifier` `withCheckedContinuation`, the callee. |
| 13_typed_throws | ok | clean; found; range ok | Dedicated `throws_clause` node with a `type` field. |
| 14_syntax_error | **error** (exit 1) `6:27: consecutive statements on a line must be separated by ';'` | 1 ERROR, 1 MISSING | Recovery is local. ERROR covers the stray `)` on line 6, and a MISSING `}` closes the actor. The actor and method are still in the tree. swiftc points at the insertion point (col 27); the ERROR node starts at the `)` (col 28). |
| 15_unicode_crlf | ok | clean; found; range ok | Byte ranges are correct after multibyte characters and CRLF. CRLF counts as one line break. Tree-sitter columns are UTF-8 byte offsets within the line. |

Summary:
- **swiftc:** accepts the 14 valid fixtures and rejects the malformed one.
- **Tree-sitter:** parses all 14 valid fixtures with no ERROR or MISSING nodes, flags the
  malformed one, finds every key construct, and returns correct byte ranges in all 15 files.

## Decision

**Tree-sitter with known gaps.** `scan` uses `tree-sitter` with `tree-sitter-swift` behind the
`SyntaxTree` trait from DESIGN.md. The gaps below are handled in the rules and tests, not by
a second parser.

**Known gaps and mitigations:**

1. **The tree shape for `@unchecked Sendable` is unusual.** The attribute sits next to the
   conformance instead of inside it. IX-SW-001 must match an `attribute` `@unchecked` whose
   next named sibling is an `inheritance_specifier`. A dedicated test covers this.
2. **Many constructs are generic nodes plus a text match.** This affects attributes,
   `Task.detached`, `withTaskGroup` and `withCheckedContinuation`. It is inherent to any
   syntax-only tool, because these are attribute or library names, not keywords. Rules that
   rely on text are `Pattern` class by definition. Shadowing and aliases (for example a local
   type named `Task`) can't be resolved without the compiler.
3. **All nominal types share one node kind.** Actors, structs, enums and classes are all
   `class_declaration`, told apart by a keyword token. Rules must check that token.
4. **Tree-sitter is not a validity oracle.** It tolerates errors and may accept code that
   swiftc rejects. We tested only one malformed file. Malformed input becomes a
   partial-analysis `Recommendation` finding, as DESIGN.md requires. Only swiftc can confirm
   syntax.
5. **The grammar may lag Swift evolution.** New syntax can parse as ERROR until the grammar
   catches up. This experiment is the canary: every new construct a rule depends on gets a
   fixture here before the rule ships.
6. **Coordinates need care.**
   - Tree-sitter columns are byte offsets; swiftc reports its own positions, as row 14 shows.
     `LineIndex` (M1.1) must compute line, column and UTF-16 positions from byte offsets
     itself, not from Tree-sitter points.
   - A plain mutable global `var` (IX-SW-005) has no fixture yet; add one in M1.

## Alternatives

- **Tree-sitter with no caveats.** Rejected as wording, not as a choice. The results support
  Tree-sitter, but gaps 1–5 are real and rules must be written with them in mind.
- **A small SwiftSyntax helper binary.** It is exact, because it uses the same parser as the
  compiler.
  - It needs a Swift toolchain to build and ship the helper, plus a versioned process/JSON
    protocol and a second language in the repo.
  - Nothing in this experiment needed it. Keep it as the fallback if a rule-relevant
    construct fails to parse in a future grammar or Swift version.
- **`swiftc -dump-parse` or `-parse` output.** It needs a toolchain on every machine that
  runs `scan`, the dump format is not stable, and it doesn't work on editor buffers or stdin
  without a toolchain. It stays useful as the reference in this experiment.

## Consequences

- **Easier:** `scan` runs with no Swift toolchain, on stdin and editor buffers, and
  deterministically. It tolerates errors, so a partly broken file still gets analysed.
- **Harder:**
  - Builds need a C compiler. That is fine on CI runners and developer machines, but should
    be documented for packaging.
  - The workspace MSRV of 1.85 holds us on `tree-sitter` 0.26. Raising it to 1.90 unlocks
    0.27; that is a separate decision.
- **Upgrades:**
  - `tree-sitter` and `tree-sitter-swift` stay pinned in `Cargo.lock`.
  - A grammar upgrade must pass `parser_experiment` with the feature on.
  - Any change in node kinds or ranges is reviewed here, not discovered through rule
    failures.
- **CI:** the experiment test runs only with `--features parser-experiment`, and CI doesn't
  enable it yet.
- **Revisit when:**
  - M1 makes tree-sitter a regular dependency of `invarix-swift` (first real use in the
    rule engine), the feature goes away, and these tests join the default suite; or
  - a Swift release adds concurrency syntax that the grammar parses as ERROR.
