# Invarix Roadmap

Each milestone pairs one part of *Build an AI Agent (From Scratch)* with one Swift capability,
and ends with something usable on a real migration. A milestone is done only when its
"Done when" line is met and recorded with evidence in `docs/PROGRESS.md`.

## Overview

| # | Book | Swift capability | Done when |
| --- | --- | --- | --- |
| 0 | — | Workspace, CI, parser experiment | Parser decided by ADR-0001 from tests on modern-syntax fixtures |
| 1 | Ch 2 | `scan`, rules IX-SW-001..004, text + JSON output, `MockProvider` | `invarix scan Counter.swift` reports IX-SW-001 with correct range and a reference |
| 2 | Ch 3–4 | `diagnose` + grouping; first end-to-end `migrate` on a tiny package; read-only `invarix mcp` | One evaluation package migrated to zero diagnostics, all gates green |
| 3 | Ch 5 | Reference catalog, skills, suppression gate with approval | Every finding and change cites a source; suppressions blocked unless approved |
| 4 | Ch 6–7 | Sessions + resume, context budget, per-target plan, `audit` → AUDIT.md | Multi-module package migrated across several sessions |
| 5 | Ch 8 | Leaf-first module ordering; Xcode projects via Apple's MCP server | One target of a real Xcode project migrated under supervision |
| 6 | Ch 9 | Independent reviewer agent | Reviewer findings attached to the migration summary |
| 7 | Ch 10 | Evaluation suite, metrics, comparison with Claude Code + `invarix mcp` | Regressions caught in CI |
| 8 | — | Second domain (compiler testing) on the same runtime | No Swift dependency in `invarix-agent`; runtime unchanged |

LSP, editor extension, SARIF and baselines come after milestone 5.

## Milestone 0 — Foundation

- [x] **M0.1 Skeleton and CI.** Crates `invarix-core`, `invarix-swift`, `invarix-cli`
      (binary named `invarix`). GitHub Actions: fmt, clippy, test, dependency check.
      `scripts/check-deps.sh`. *Done when:* CI is green and `invarix --version` prints.
- [x] **M0.2 Parser experiment.** ~15 original Swift fixtures covering modern concurrency
      syntax plus malformed and Unicode files. Parse each with Tree-sitter; compare with
      `swiftc -parse`. *Done when:* `docs/adr/0001-swift-parser.md` is accepted with the
      results table.
- [ ] **M0.3 Open decisions recorded.** License choice and diagnostic-capture approach
      written as ADRs (proposed is fine), name check done.

## Milestone 1 — Deterministic scan

- [x] **M1.1 Core model.** `Source`, `SourceId`, `LineIndex` (UTF-8 offsets → line/col and
      UTF-16), `Finding`, `FindingClass`, `Severity`, `Confidence`. Property tests for offsets.
- [x] **M1.2 Rule engine.** `Rule` trait, static registry, fixed order, rule metadata.
- [x] **M1.3 IX-SW-001** `@unchecked Sendable`, with positive, negative, legitimate-use,
      malformed fixtures and snapshot tests.
- [ ] **M1.4 CLI scan.** `invarix scan <paths>` and `--stdin --language swift`;
      text output as `file:line:col: severity: [rule] message`; `--format json`;
      exit codes 0/1/2/3.
- [ ] **M1.5 Rules IX-SW-002..004** with fixtures.
- [ ] **M1.6 References.** Minimal `knowledge/swift/references.toml`; each rule links at
      least one verified official source; `invarix explain <rule>`.
- [ ] **M1.7 MockProvider and provider types** in `invarix-llm` (first async crate),
      tested in isolation. *(Book ch 2.)*

## Milestones 2–8

Broken into tasks when the previous milestone is done. See `docs/DESIGN.md` for scope.
