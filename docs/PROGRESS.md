# Invarix Development Progress

## Current milestone

M0 — Foundation

## Current task

M0.1 — Skeleton and CI. Status: implemented locally, all validation commands pass; waiting
for the first green CI run on GitHub (the roadmap "done when" requires it). Tick the
ROADMAP box once CI is green.

## Completed tasks

| Task | Date | Evidence |
| --- | --- | --- |
| Repo created with docs and empty workspace | YYYY-MM-DD | first commit |
| M0.1 Skeleton and CI (local) | 2026-11-28 | `invarix --version` prints `invarix 0.1.0`; fmt, clippy, test (4 tests) and `check-deps.sh` pass locally; `check-deps.sh` exits 1 when core is given a dev-dependency on swift (tested in a scratch copy) |

## Validation (last session)

2026-11-28, local macOS, rustc 1.100.0, cargo 1.100.0:

- `cargo fmt --all -- --check`: exit 0, no diff.
- `cargo clippy --workspace --all-targets -- -D warnings`: exit 0, no warnings.
- `cargo test --workspace`: exit 0; 1 unit test (invarix-core), 3 integration tests
  (invarix-cli: `--version`, `--help`, no-args exit code 2).
- `./scripts/check-deps.sh`: exit 0, `check-deps: OK (checked: invarix-core)`.
- CI on GitHub: not run yet (not pushed).

## Architectural decisions

None yet. ADRs live in `docs/adr/`.

## Known limitations

- `scripts/check-deps.sh` needs `python3` (preinstalled on `ubuntu-latest` and macOS).
- CI actions are pinned by tag (`@v5`, `@stable`, `@v2`), not by commit SHA.
- `invarix-swift` and `invarix-cli` reference their path dependencies with `use … as _;`
  to satisfy cargo's `unused_dependencies` lint until real use arrives in M1.
- The workspace sets `clippy::unwrap_used`/`expect_used` to `warn` and CI uses
  `-D warnings`, so tests must use `?` instead of `unwrap`. Consider a `clippy.toml`
  with `allow-unwrap-in-tests = true` / `allow-expect-in-tests = true`.

## Blockers

None.

## Next action

Push and confirm CI is green, then tick M0.1 in `docs/ROADMAP.md`. After that, M0.2: the
parser experiment (~15 original Swift fixtures, Tree-sitter vs `swiftc -parse`, ADR 0001).
