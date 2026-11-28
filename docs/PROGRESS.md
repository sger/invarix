# Invarix Development Progress

## Current milestone

M0 — Foundation

## Current task

M0.3 — Open decisions recorded. Status: not started.

## Completed tasks

| Task | Date | Evidence |
| --- | --- | --- |
| Repo created with docs and empty workspace | YYYY-MM-DD | first commit |
| M0.1 Skeleton and CI | 2026-11-28 | `invarix --version` prints `invarix 0.1.0`; fmt, clippy, test and `check-deps.sh` pass; `check-deps.sh` exits 1 when core gets a dev-dependency on swift (scratch copy); GitHub Actions run 46125904742 on main: success |
| M0.2 Parser experiment | 2026-11-28 | ADR 0001 accepted by the owner; | 15 fixtures in `fixtures/swift/parser/`; `scripts/swiftc-parse-fixtures.sh`: 14 ok, 1 error (`14_syntax_error`); `parser_experiment` (feature `parser-experiment`): 5 tests pass, all 14 valid fixtures parse clean, every key construct found, byte ranges correct; ADR 0001 written |

## Validation (last session)

2026-11-28, local macOS, rustc 1.100.0, cargo 1.100.0, Apple Swift 6.4.2 (swiftlang-6.4.2.1.9):

- `cargo fmt --all -- --check`: exit 0.
- `cargo clippy --workspace --all-targets -- -D warnings`: exit 0, no warnings.
- `cargo test --workspace`: exit 0; 4 tests (1 core unit, 3 CLI integration). The
  experiment target compiles to 0 tests without the feature.
- `./scripts/check-deps.sh`: exit 0, `check-deps: OK (checked: invarix-core)`.
- `cargo clippy -p invarix-swift --all-targets --features parser-experiment -- -D warnings`: exit 0.
- `cargo test -p invarix-swift --features parser-experiment --test parser_experiment`: exit 0, 5 passed.
- `./scripts/swiftc-parse-fixtures.sh`: 14 ok, `14_syntax_error.swift: error (exit 1)
  6:27: consecutive statements on a line must be separated by ';'`.

## Architectural decisions

- ADR 0001 — Swift parser: Tree-sitter with known gaps (Accepted, 2026-11-28).

## Known limitations

- `scripts/check-deps.sh` needs `python3` (preinstalled on `ubuntu-latest` and macOS).
- CI actions are pinned by tag (`@v5`, `@stable`, `@v2`), not by commit SHA.
- `invarix-swift` and `invarix-cli` reference their dependencies with `use … as _;` to
  satisfy cargo's `unused_dependencies` lint until real use arrives in M1. This includes
  the optional `tree-sitter` and `tree-sitter-swift`, under `cfg(feature = "parser-experiment")`.
- The workspace sets `clippy::unwrap_used`/`expect_used` to `warn` and CI uses
  `-D warnings`, so tests must use `?` instead of `unwrap`. Consider a `clippy.toml`
  with `allow-unwrap-in-tests = true` / `allow-expect-in-tests = true`.
- CI doesn't enable `parser-experiment`, so the experiment isn't linted or run in CI.
- `tree-sitter` is held at 0.26 because 0.27 requires Rust 1.90 (workspace MSRV is 1.85).
- The parser gaps (the `@unchecked` tree shape, text-matched generic nodes, one node kind
  for all nominal types, no validity oracle, grammar lag, byte columns) are listed in ADR 0001.

## Blockers

None.

## Next action

M0.3: record the open decisions (license choice, diagnostic-capture approach) as ADRs
(Proposed is fine) and do the name check.
