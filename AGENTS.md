# AGENTS.md — Invarix

Invarix is an open-source, local-first Rust agent that migrates Swift code to Swift 6
concurrency. It accepts a change only when deterministic tools (the compiler, the tests,
Invarix's own gates) agree. **AI proposes, deterministic tools verify.**

The runtime is generic; Swift 6 migration is its first application.

## Read first, every session

1. `docs/PROGRESS.md` — the current task and the next action. Start there.
2. `docs/ROADMAP.md` — milestones and their "done when" criteria.
3. `docs/DESIGN.md` — read only the sections the task needs.
4. `docs/adr/` — decisions already made. Do not re-decide them silently.

Do not assume the docs match the code. Check the code and tests.

## Hard rules

1. **Architecture boundary.** `invarix-core`, `invarix-agent` and `invarix-llm` must never
   depend on `invarix-swift` or `invarix-migrate`. `scripts/check-deps.sh` enforces this in CI.
2. **No crate before its milestone.** Current crates: `invarix-core`, `invarix-swift`,
   `invarix-cli`. Do not create empty crates for future work.
3. **Dependencies.** Add one only when the current task needs it. State why in your report.
   Prefer the standard library. `invarix-core` and `invarix-swift` stay synchronous: no
   async runtime there.
4. **Errors.** `thiserror` in library crates, `anyhow` only in `invarix-cli`. No `unwrap`,
   `expect` or `panic!` in library code outside tests, except for documented invariants.
   No `unsafe`.
5. **Determinism.** Same input, same output: stable ids, sorted results, no timestamps or
   random values in findings.
6. **Honest findings.** Never present a `Pattern` or `Heuristic` finding as
   compiler-confirmed. Never report that the compiler or tests ran unless they did.
7. **Tests with every change.** Unit tests for logic, snapshot tests (`insta`) for output.
   Fixtures are original code written from public Swift documentation. Never copy code from
   private or employer codebases.
8. **Security.** No shell-string execution: build argument lists explicitly. Every path is
   canonicalised and must stay inside the workspace root. No network access in
   `invarix-core` or `invarix-swift`.

## Scope

- One roadmap task per session. Do not implement future milestones.
- Stop and ask before: changing a public output format, choosing a license, deviating from
  `docs/DESIGN.md`, adding a heavy dependency, or anything destructive.
- Significant decisions get an ADR: copy `docs/adr/0000-template.md` to
  `docs/adr/NNNN-short-title.md`.

## Session workflow

1. Read `docs/PROGRESS.md` and state the task you will do.
2. Show a short plan. Wait for approval.
3. Implement in small steps.
4. Run the validation commands below.
5. Report: what changed, files touched, dependencies added, commands run with their
   **actual** output, and known limitations.
6. Update `docs/PROGRESS.md` (completed task with evidence, next action).
7. Suggest a commit message. **Do not commit or push.**

## Validation commands

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
./scripts/check-deps.sh
```

If a command cannot run, say why. Never claim it passed.

## Style

- Rust edition 2024, default `rustfmt`, clippy clean with `-D warnings`.
- Document public items and invariants. Keep the public surface small.
- Small modules, explicit types at crate boundaries, no speculative abstractions.
