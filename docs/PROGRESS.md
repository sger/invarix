# Invarix Development Progress

## Current milestone

M1 — Deterministic scan (M0.3 is still open; the owner chose to start M1 first)

## Current task

M1.1–M1.4 — First vertical slice. Status: implemented. M1.1–M1.3 done; M1.4 waits for
the owner to accept the 5 pending CLI snapshots (`cargo insta review`), then a green
`cargo test --workspace`. Tick M1.4 in `docs/ROADMAP.md` after that.

## Completed tasks

| Task | Date | Evidence |
| --- | --- | --- |
| Repo created with docs and empty workspace | YYYY-MM-DD | first commit |
| M0.1 Skeleton and CI | 2026-11-28 | `invarix --version` prints `invarix 0.1.0`; fmt, clippy, test and `check-deps.sh` pass; `check-deps.sh` exits 1 when core gets a dev-dependency on swift (scratch copy); GitHub Actions run 46125904742 on main: success |
| M0.2 Parser experiment | 2026-11-28 | ADR 0001 accepted by the owner; 15 fixtures in `fixtures/swift/parser/`; `scripts/swiftc-parse-fixtures.sh`: 14 ok, 1 error (`14_syntax_error`); `parser_experiment`: 5 tests pass, all 14 valid fixtures parse clean, every key construct found, byte ranges correct |
| M1.1 Core model | 2026-11-28 | `invarix-core`: `Source`, `SourceId`, `Fingerprint` (FNV-1a, reference vectors), `LineIndex` (LF/CRLF, byte + UTF-16 columns), `Span`, `Finding` + classes; 14 tests incl. 2 proptests (offset round-trips, never panics) |
| M1.2 Rule engine | 2026-11-28 | `invarix-swift`: `SyntaxTree` trait (tree-sitter hidden), `Rule` trait per DESIGN.md, static registry sorted by id, `Scanner`, `IX-SW-000` partial-analysis finding; 11 tests incl. 2 never-panic proptests |
| M1.3 IX-SW-001 | 2026-11-28 | Rule + positive/negative/legitimate-use/malformed fixtures in `fixtures/swift/rules/ix-sw-001/` (`swiftc -parse`: valid ones ok, malformed rejected); 5 assertion tests + 4 insta snapshots (accepted by the owner) |
| M1.4 CLI scan (pending snapshots) | 2026-11-28 | `invarix scan Counter.swift` → `Counter.swift:1:22: warning: [IX-SW-001] …`, exit 1; stdin → `<stdin>:1:22: …`, exit 1; `--format json` with `schema_version` 1; 11 assert_cmd tests, 5 snapshots pending |

## Validation (last session)

2026-11-28, local macOS, rustc 1.100.0, cargo 1.100.0:

- `cargo fmt --all -- --check`: passed, exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: passed, exit 0.
- `cargo test --workspace --no-fail-fast`: exit 101. Every test passes except the 5 new
  CLI snapshots in `crates/invarix-cli/tests/scan.rs` (`counter_text`, `counter_json`,
  `stdin_text`, `stdin_json`, `ix_sw_001_dir_text`), which wait for the owner's acceptance.
  Passing: invarix-core 14, invarix-swift 11 unit + 9 `ix_sw_001` + 5 parser experiment,
  invarix-cli 5 unit + 3 `cli` + 6 of 11 `scan`.
- `./scripts/check-deps.sh`: passed, exit 0, `check-deps: OK (checked: invarix-core)`.

## Architectural decisions

- ADR 0001 — Swift parser: Tree-sitter with known gaps (Accepted, 2026-11-28).
- `--fail-on` defaults to `warning` (owner's choice for M1); DESIGN.md updated.
- JSON output format v1 approved by the owner in the M1 plan: envelope
  `{schema_version, findings}`; each finding carries `schema_version`, `source_id`,
  `path` (null for stdin), `range` with `offset`/`line`/`column`/`utf16_column` (1-based,
  byte columns), `references` with `id`/`title`/`url`.

## Known limitations

- Workspace root is the current directory; no `invarix.toml` yet.
- Column numbers count UTF-8 bytes (like swiftc); `utf16_column` is provided for LSP.
- References are inline in rule metadata until the catalog arrives (M1.6); DESIGN.md
  describes them as catalog ids.
- `IX-SW-000` (partial analysis) is engine-reserved, not a rule. Its `evidence` is empty
  and its range can cover a large ERROR region (lines 1–8 in `malformed.swift`).
- Directory walks skip hidden directories (including `.build`) and symlinked
  directories; symlinked files outside the root are skipped with a note on stderr.
- Writing to a closed pipe (e.g. `| head`) exits 3.
- Exit 3 is covered by a unit test of the error mapping only; no CLI test can trigger it.
- `scripts/check-deps.sh` needs `python3`. CI actions are pinned by tag, not SHA.
- Tests must use `?` instead of `unwrap` (`clippy::unwrap_used` + `-D warnings`).
- `tree-sitter` is held at 0.26 because 0.27 requires Rust 1.90 (MSRV 1.85).
- ADR 0001's "Reproduce" command still says `--features parser-experiment`; the feature
  was removed in M1.2 (the experiment now runs in the default suite). Left unedited
  because the ADR is Accepted.
- Swift version / Approachable Concurrency for evaluation packages is undecided; it
  first matters in M2 (ADR then).

## Blockers

None. M1.4 waits for the owner to accept the CLI snapshots.

## Next action

Owner: `cargo insta review` for the 5 CLI snapshots, then re-run validation and tick
M1.4. Then either M0.3 (open decisions as ADRs) or M1.5 (rules IX-SW-002..004).
