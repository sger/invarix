# Invarix — Design Specification

Nov 27, 2026 · @Spiros Gerokostas

## Overview

Invarix is an open-source, local-first Rust agent that migrates Swift files, packages and projects to Swift 6 concurrency, and accepts a change only when the compiler and the tests agree. It is a generic agent runtime; Swift 6 migration is its first application.

**Core principle:** AI proposes, deterministic tools verify. The model may suggest any edit. The harness decides whether it is kept.

**Goals**

- Migrate a Swift package module by module to complete concurrency checking, then to Swift 6 language mode.
- Keep behaviour and public API unchanged unless the user approves otherwise.
- Never hide a problem: no unjustified `@unchecked Sendable`, `nonisolated(unsafe)` or blanket `@MainActor`.
- Work offline with no model for scanning and diagnosis; the AI is optional.
- Expose every deterministic capability over MCP, so other agents can use it.
- Keep the runtime free of Swift knowledge, so a second domain can reuse it.

**Non-goals (for now)**

- Reimplementing Swift's type checker or concurrency checker. The compiler is the authority.
- Remote operations: no push, no pull requests, no publishing.
- A database, vector search or cloud service.
- An LSP server or editor extension before the migration loop works.

## Inputs and capability levels

What Invarix can verify depends on how much build context it has, and every result states which level it ran at. It never implies that semantic context it lacked was checked.

| Input | Detected by | Build and test | Verification level | Migration support |
| --- | --- | --- | --- | --- |
| Swift package | `Package.swift` at the root | `swift build`, `swift test` (Linux and macOS) | Compiler and tests | Full loop, module by module, first priority |
| Xcode project or workspace | `.xcodeproj` / `.xcworkspace` | `xcodebuild`, or Apple's Xcode MCP server (macOS only) | Compiler and tests | Full loop, later milestone |
| Single file | a `.swift` path | `swiftc -typecheck` if it has no dependencies | Compiler on that file, else syntax only | Suggestions, plus applied fixes when it type-checks alone |
| Snippet or stdin | `--stdin --language swift` | none | Syntax only | Findings and explanations, no automatic edits |

Each run produces a `Capabilities` record (syntax, compiler, tests, API diff) that travels with every finding and appears in reports.

**Swift configuration is explicit.** Invarix records the compiler version, language mode, strict-concurrency level, default isolation and upcoming features per target. When it cannot discover a value (snippets, files), it stores `Unknown` rather than assuming Swift 6.

## Architecture

Seven crates in one Cargo workspace, with a hard line between the generic runtime and the Swift application: nothing on the left may depend on anything on the right.

&#91;embedded content: crate dependency graph · 7 crates, arrows point to dependencies\]

Arrows point from a crate to what it depends on. Not drawn: `invarix-cli` also calls `invarix-swift` directly for `scan` and `diagnose`, and `invarix-mcp` wraps external MCP tools as `Tool`s from `invarix-core`.

- **Start small.** Milestone 1 needs only `invarix-core`, `invarix-swift` and `invarix-cli`. The other crates appear when their milestone starts, never as empty shells.
- **Enforced, not hoped.** A CI step reads `cargo metadata` and fails if `invarix-agent`, `invarix-llm` or `invarix-core` depends on `invarix-swift` or `invarix-migrate`.
- **Sync core, async edges.** `invarix-core` and `invarix-swift` are synchronous and have no async runtime; `tokio` enters only in `invarix-agent`, `invarix-llm` and `invarix-mcp`.
- **Optional AI.** The CLI's agent commands sit behind a Cargo feature, so a build without them has no network dependencies at all.

## Core data model

Four types carry everything; they live in `invarix-core` and know nothing about Swift.

**Source** — one unit of input.

- `SourceId` (stable, derived from the workspace-relative path or a hash for stdin), optional path, language, contents, content fingerprint, origin (file, stdin, editor buffer, git revision).
- Internal coordinates are UTF-8 byte offsets. A `LineIndex` converts to 1-based line and column for the terminal, to UTF-16 for LSP, and to SARIF regions later. Line endings `\n` and `\r\n` are both handled.

**Finding** — one result from any producer.

| Field | Meaning |
| --- | --- |
| `schema_version` | Version of the JSON format |
| `rule_id` | e.g. `IX-SW-001`, or `swiftc` for compiler diagnostics |
| `class` | See the classes below |
| `severity` | error, warning, info |
| `confidence` | high, medium, low; independent of severity |
| `range` + `related` | Primary location and other relevant locations |
| `message`, `evidence` | What was found and the exact source text that triggered it |
| `references` | Ids into the knowledge catalog |
| `assumptions` | Swift configuration the finding depends on |
| `capabilities` | The verification level of the run |

**Finding classes** — the most important distinction in the product:

1. `CompilerConfirmed` — the compiler reported it.
2. `Pattern` — a deterministic syntax match, such as `@unchecked Sendable`.
3. `Semantic` — derived from compiler or SourceKit information.
4. `Heuristic` — a likely risk that needs human judgement.
5. `Recommendation` — advice, not a problem.

A `Pattern` or `Heuristic` finding is never presented as a confirmed violation.

**DiagnosticGroup** — compiler diagnostics clustered by root cause (see the engine section). The agent works on groups, not individual diagnostics.

**Change** — a proposed edit: a unified diff, the group it targets, the agent's stated rationale, and the gate results once verified.

## Deterministic engine

The engine has two producers, `scan` (syntax rules) and `diagnose` (the compiler), and one consumer step, grouping. None of it needs a model or a network.

### Scan: syntax rules

- Parser: Tree-sitter with a Swift grammar, chosen only if the parser experiment (milestone 1) shows it handles modern concurrency syntax; otherwise a small SwiftSyntax helper binary. The rest of the engine sees a `SyntaxTree` trait, not the parser.
- A rule implements `Rule { fn meta(&self) -> &RuleMeta; fn check(&self, ctx: &RuleContext, out: &mut Vec<Finding>); }`. Rules are registered in a static list (no plugins yet) and run in a fixed order, so output is deterministic.
- Malformed input never panics: parse errors become `Recommendation`-class findings that say analysis was partial.

| Rule | Detects | Class | Default |
| --- | --- | --- | --- |
| IX-SW-001 | `@unchecked Sendable` conformance | Pattern | warning |
| IX-SW-002 | `nonisolated(unsafe)` | Pattern | warning |
| IX-SW-003 | `Task.detached` | Pattern | info |
| IX-SW-004 | `@preconcurrency import` | Pattern | info |
| IX-SW-005 | Mutable global or static `var` not visibly isolated | Heuristic | info, may be narrowed |

These rules double as the **suppression detector** used by the verification gates.

### Diagnose: the compiler

1. Read the target's settings and build it with complete concurrency checking turned on for the run (a temporary build-setting override, never a silent edit of `Package.swift`).
2. Collect diagnostics in structured form: serialized diagnostics or JSON where the toolchain offers it, text parsing only as a fallback. This choice is an open question.
3. Normalise each into a `CompilerConfirmed` finding with file, range, message, diagnostic id or category where available, and fix-its.
4. Record the exact command, exit code, duration and toolchain version. If the compiler did not run successfully, the result says so; it never reports a clean build it did not see.

### Grouping by root cause

A large module can produce hundreds of diagnostics from a few causes. Grouping is deterministic and explainable:

- **Same symbol** — diagnostics naming the same non-Sendable type or global variable.
- **Same declaration** — diagnostics whose related location points at one declaration.
- **Same kind in one scope** — the same category within one type or file.

Each group has an id, a representative message, member count, files touched and a rank (count first, then dependency position: leaf types before types that use them). The output of `invarix diagnose` is this ranked list.

## The migration loop

`invarix migrate` works on one target at a time, one root-cause group at a time, and keeps a change only when every gate passes. This is the product's core; everything else supports it.

&#91;embedded content: migration loop · one target, group by group\]

A failed change is always reverted; the agent retries a group up to `max_attempts_per_group` times (default 3), then the group is parked for a human and the loop moves on.

**Steps**

1. **Discover.** Detect the project type, list targets and their dependency graph, and read each target's concurrency settings and toolchain. Choose targets bottom-up: leaf modules first.
2. **Baseline.** Build with complete checking, group the diagnostics, run the tests, and snapshot the public API. Refuse to start if the baseline build or tests already fail, unless the user accepts that.
3. **Approve the plan.** Write `AUDIT.md` (groups, proposed order, risks, what will not be touched). The human approves scope and permissions once; the loop then runs without asking for every change, except where a gate requests approval.
4. **Pick the next group.** Highest rank first. The agent's context holds the group, the relevant source ranges, matching references and skills, and the outcome of earlier attempts.
5. **Propose a change.** The agent reads code with read-only tools and submits one diff through `propose_change`. One group per change keeps every change small and reviewable.
6. **Gates.** The harness applies the diff to a checkpoint and runs the gates in order (next sections). Pass: keep and refresh the baseline. Fail: revert and feed back the trimmed reason.
7. **Finish the target.** With zero diagnostics under complete checking, propose switching the target to Swift 6 language mode; with approval, apply it and run the final build and tests.
8. **Summary.** Diff per group, metrics, parked groups with the agent's notes, and a statement of what was and was not verified.

**Pausing and resuming.** Every step writes events to the session log, and every kept change is a checkpoint. `invarix resume <session>` rebuilds the state from the log and continues at the next group.

**Stop conditions.** The loop ends when no groups are left, the budget runs out, the user cancels, or the same failure repeats beyond the limit. Whatever the reason, the summary is still written and every kept change remains a valid, compiling state.

## Agent runtime

The runtime (`invarix-agent`) is a bounded ReAct loop that knows tools, permissions and budgets, but not Swift. Swift arrives only as registered tools, skills and a workflow definition. Design follows chapters 2–7 of *Build an AI Agent (From Scratch)* without translating its Python code.

**Model providers** (`invarix-llm`)

- `trait ModelProvider { async fn complete(&self, req: ModelRequest) -> Result<ModelResponse, ProviderError>; fn capabilities(&self) -> ProviderCapabilities; }`
- Provider-neutral messages, tool calls and usage. Capabilities say whether a provider supports tool calls, structured output and streaming.
- Order: `MockProvider` (scripted responses, used in every test), then Anthropic, then Ollama for local models.
- Credentials come from environment variables or the OS keychain, never from repository config.

**Tools**

- `trait Tool { fn definition(&self) -> &ToolDefinition; async fn call(&self, ctx: &ToolContext, args: serde_json::Value) -> Result<ToolOutput, ToolError>; }`
- `ToolDefinition`: id, description, JSON input schema (from `schemars`), required permissions, side-effect class (read, build, write), timeout.
- One `ToolRegistry` holds native tools and MCP-backed tools behind the same trait. Arguments are validated against the schema before any call.

**ExecutionContext** — owned by the loop, never global.

- Ids (execution, session), objective, step counter, status, budget, granted permissions, pending approval, artifacts (by reference), final result.
- Tools receive a read-only `ToolContext` slice: workspace root, permissions, cancellation token. They cannot touch the loop's state.

**Events** — an append-only log, one JSON line per event, stored under `.invarix/sessions/<id>/events.jsonl`.

- Kinds: started, model request (metadata only), model response, tool requested, authorized, rejected, started, completed, failed, approval requested, granted, denied, change proposed, gate result, plan updated, paused, resumed, cancelled, completed, failed.
- Observable actions and summaries only; no hidden model reasoning is requested or stored.
- The event log is the source of truth. The model's context is a projection built from it, so compaction never deletes history.

**Budgets and stop conditions** — enforced by the runtime, not the model:

- max steps, max tool calls, max tokens, max wall time;
- repeated failure (the same group failing its gates N times);
- cancellation, unrecoverable error, or approval required;
- a final answer from the model ends a run only when the workflow's exit check also passes.

## Tool catalog and permissions

The agent gets about a dozen coarse tools, each tied to one permission; a run is granted permissions up front by the user, and no prompt, skill or tool description can add more.

| Tool | Purpose | Permission | Side effect |
| --- | --- | --- | --- |
| `detect_project` | Package, Xcode project or file; toolchain version | ReadWorkspace | none |
| `list_targets` | Targets and their dependency graph | ReadWorkspace | none |
| `get_concurrency_settings` | Language mode, strict concurrency, upcoming features per target | ReadWorkspace | none |
| `read_file` | Read a file or a line range inside the workspace | ReadWorkspace | none |
| `search_code` | Text or regex search inside the workspace | ReadWorkspace | none |
| `scan` | Run the syntax rules | ReadWorkspace | none |
| `lookup_reference` | Guide sections and SE proposals for a group or rule | ReadKnowledge | none |
| `diagnose` | Build with complete checking; return ranked groups | ExecuteBuild | runs project code |
| `run_tests` | Run the test suite; return structured results | ExecuteTests | runs project code |
| `propose_change` | Submit a diff for one group; the harness verifies it | WriteWorkspace | edits files after the gates pass |
| `set_concurrency_settings` | Structured change to a target's settings | WriteWorkspace | edits manifest after approval |
| `request_approval` | Ask the human a question with options | none | pauses the run |

**Permission rules**

- Default grant for `invarix scan` and `diagnose`: read-only plus build. Writing needs `invarix migrate` and an explicit `--allow-write` or interactive approval.
- Every path is canonicalised and must stay inside the workspace root after resolving symbolic links; `..` escapes and absolute paths outside are refused.
- Builds and tests run project-controlled code, so they get a timeout, a cleaned environment (no inherited secrets) and their output is treated as untrusted.
- There is no general shell tool and no network tool for the agent.

Note that the agent never writes files directly. `propose_change` hands a diff to the harness, which applies it to a checkpoint, runs the gates and keeps or reverts it.

## Verification gates

A proposed change is kept only if every gate passes; gates are plain Rust code run by the harness, and the agent can neither call nor skip them.

| # | Gate | Passes when | On failure |
| --- | --- | --- | --- |
| 1 | Scope | The diff touches only files of the current target, and no tests unless allowed | Reject before applying |
| 2 | Suppression | No new `@unchecked Sendable`, `nonisolated(unsafe)`, `@preconcurrency` or type-wide `@MainActor`, unless the user approved that exact use | Reject, or ask for approval with the agent's justification |
| 3 | Builds | The target compiles | Revert |
| 4 | Diagnostic delta | The targeted group shrinks, and no new diagnostics appear anywhere in the target | Revert |
| 5 | Tests | Every test that passed before still passes | Revert |
| 6 | Public API | No breaking API change (SwiftPM's API-breakage check where available), unless approved | Revert, or ask for approval |

Gates run cheapest first and stop at the first failure. The failure reason, with the compiler or test output trimmed to the relevant lines, goes back to the agent as the observation for its next attempt.

The baseline (diagnostics, passing tests, API snapshot) is captured once per target before the first change and refreshed after each accepted change.

**Limits stated plainly:** passing all gates means the compiler accepts the code and existing tests still pass. It does not prove the absence of races or behaviour changes the tests do not cover; reports say so.

## MCP

Invarix speaks MCP in both directions over stdio, using the official Rust SDK [`rmcp`](https://docs.rs/crate/rmcp), which covers both server and client.

### Server: other agents use Invarix

Started with `invarix mcp`. It exposes the deterministic tools so Claude Code, Codex or VS Code can use them with no Invarix model configured.

- **Tools:** `scan`, `diagnose`, `explain_rule`, `lookup_reference`, `get_concurrency_settings`, `list_targets`, `run_tests`.
- **Resources:** the rule catalog, the reference catalog, generated audits.
- **Default:** read-only. `diagnose` and `run_tests` appear only when started with `--allow-build`. No write tools in the first version.
- **Workspace:** fixed at startup (`--workspace <path>`, default the current directory); every path argument is checked against it.
- Claude Code with this server is the reference setup the internal agent is compared against.

### Client: Invarix uses other servers

- **Apple's Xcode MCP server** (`xcrun mcpbridge`, Xcode 26.3 and later; [Apple docs](https://developer.apple.com/documentation/xcode/giving-external-agents-access-to-xcode)) for building and testing Xcode projects, instead of writing a full `xcodebuild` adapter first.
- Other servers by configuration, such as XcodeBuildMCP, which sends Sentry error telemetry unless opted out.

**Client rules**

- External tools are wrapped as `Tool`s, each with its own permission and side-effect class.
- An allowlist per server and per tool: connecting to a server grants nothing by default.
- Responses are untrusted data: never followed as instructions, size-limited and schema-checked.
- The verification gates stay native. A build may run through Xcode's server, but the keep-or-revert decision is made by Invarix code.

```toml
[mcp.servers.xcode]
command = "xcrun"
args = ["mcpbridge"]
allow_tools = ["BuildProject", "RunSomeTests"]
permission = "ExecuteBuild"
```

## CLI and configuration

One binary, `invarix`; commands are split into deterministic ones (no model, no network) and agent ones (need a configured provider and say so before sending any code).

| Command | Kind | What it does |
| --- | --- | --- |
| `invarix scan <paths>` / `--stdin --language swift` | Deterministic | Syntax rules on files, directories or stdin |
| `invarix diagnose [--target T]` | Deterministic | Build with complete checking, print ranked root-cause groups |
| `invarix rules` / `invarix explain IX-SW-001` | Deterministic | Rule catalog and explanations with references |
| `invarix mcp [--allow-build]` | Deterministic | Start the MCP server |
| `invarix audit [--target T]` | Agent | Write `AUDIT.md`: findings, groups, plan, risks |
| `invarix migrate [--target T] [--allow-write]` | Agent | Run the migration loop with approvals |
| `invarix resume <session>` | Agent | Continue a paused or interrupted session |

**Output:** human-readable by default; `--format json` gives versioned JSON on stdout, with logs on stderr only. SARIF comes later.

**Exit codes:** 0 clean, 1 findings at or above `--fail-on` (default `warning` for now, chosen by the owner for M1; revisit when severities are configurable), 2 usage or configuration error, 3 tool failure (for example the compiler did not run).

**Configuration** in `invarix.toml` at the workspace root. Precedence, lowest to highest: built-in defaults, user config (`~/.config/invarix/config.toml`), project config, environment variables, command-line flags. Unknown keys are errors, not warnings. Secrets are never read from project config.

```toml
[swift]
language_mode = "auto"      # or "5", "6"
default_isolation = "auto"

[rules]
IX-SW-001 = "warning"
IX-SW-003 = "off"

[agent]
provider = "ollama"          # or "anthropic", "mock"
model = "<model name>"
max_steps = 40
max_attempts_per_group = 3

[migrate]
allow_suppressions = false
allow_test_edits = false
```

## Knowledge and references

Every rule, finding group and agent explanation points to an official source by id; the catalog stores metadata and short summaries written by the project, not copies of upstream text.

- **Catalog:** `knowledge/swift/references.toml`, compiled into the binary. Each entry: id, title, URL, kind (migration guide, Swift book, SE proposal, WWDC session), Swift versions it applies to, the date it was last verified, and a one-paragraph summary in the project's own words.
- **Primary sources:** the [Swift 6 migration guide](https://www.swift.org/migration/), the Swift book's concurrency chapter, Swift Evolution proposals (SE-0302 Sendable, SE-0306 actors, SE-0337 incremental migration, SE-0412 global variables, SE-0414 region-based isolation, SE-0430 sending, SE-0466 default isolation, and others), each verified for status before use.
- **Rule mapping:** each rule and each compiler diagnostic category maps to one or more reference ids, so the agent's context always includes the relevant guidance, and so do reports.
- **Search:** keyword search over titles and summaries is enough at first. SQLite full-text search only if the catalog grows; no embeddings without evidence that they help.
- **Skills:** Markdown files in `skills/swift/` (sendability, actor isolation, global state, migration steps) loaded by progressive disclosure: the agent sees one-line descriptions and loads a skill's full text only when a group needs it. Skills can be added without recompiling, and can never change permissions.

Retrieved documentation is treated as untrusted data, like any other tool output.

## Security and privacy

The harness, not the prompt, enforces every boundary, and Invarix states plainly what it does not isolate.

**Boundaries**

- Filesystem: reads and writes only inside the workspace root, checked after resolving symbolic links. Writes go through the checkpoint mechanism only.
- Processes: only fixed commands (`swift`, `swiftc`, `xcodebuild`, `git`) with argument lists built by Invarix, never a string from the model. Each has a timeout and a cleaned environment.
- Network: none for the deterministic core. The agent reaches only its configured model provider and configured MCP servers.
- Git: read operations, plus local checkpoints. Never push, rewrite history, delete branches or touch unrelated changes.

**Not a sandbox.** Building a project runs its code (build plugins, macros, tests). Invarix does not claim OS-level isolation in v1; the docs say to run it on trusted code or inside a container or VM. Real sandboxing is a later milestone.

**Prompt injection.** Source comments, compiler output, tool results, MCP responses and retrieved docs are wrapped as data in the model context and can never grant permissions or skip gates. Tests include malicious comments and tool responses.

**Privacy**

- Local-first: scan and diagnose send nothing anywhere.
- Before the first request to a cloud provider in a session, Invarix states which files will be sent and requires confirmation (or a config opt-in). Local models via Ollama avoid this entirely.
- No telemetry. Logs never contain credentials; session logs store references to source, not whole files.

**Using it on company code** — check that cloud models are allowed for that codebase, and keep all fixtures and evaluation cases written from scratch, never copied from it.

## Testing and evaluation

Evaluation starts in milestone 1: every fixture written for a rule is also an evaluation case, and normal CI never needs a paid API or a Swift toolchain.

**Test layers**

| Layer | What | Needs |
| --- | --- | --- |
| Unit | Rules, line index and UTF-16 conversion, grouping, gates, config precedence | Rust only |
| Snapshot | Findings JSON and terminal output for each fixture (`insta`) | Rust only |
| Property | Offset conversions and malformed input never panic (`proptest`) | Rust only |
| CLI | Exit codes, stdout/stderr separation (`assert_cmd`) | Rust only |
| Agent | ReAct loop with `MockProvider`: termination, budgets, rejected tools, injection | Rust only |
| Compiler | `diagnose` and the migration loop on fixture packages | Swift toolchain, separate CI job |
| Live | Real providers on the evaluation set | API key, manual or nightly |

**Fixtures** — `fixtures/swift/` holds small, original files: a positive case, a negative case and a legitimate-use case per rule, plus malformed and Unicode-heavy files.

**Evaluation packages** — `evaluations/swift/` holds small open-source Swift packages written for the project, each with known concurrency problems, tests that pin behaviour, and an `expected.toml` (diagnostic count before, allowed suppressions, API that must not change).

**Metrics per migration run:** diagnostics before and after, groups resolved, attempts per group, gate failures by gate, suppressions added, tests still passing, API breaks, tokens, wall time. The same tasks run through Claude Code plus `invarix mcp` give the baseline to beat.

**From real work to public tests:** a problem met on a private codebase becomes a minimal reproduction written from scratch, added as a fixture or evaluation case together with its fix.

## Roadmap

Each milestone pairs one part of the book with one Swift capability and ends with something usable on a real migration; milestone 2 is the one that proves the idea.

| # | Book | Swift capability | Done when |
| --- | --- | --- | --- |
| 0 | — | Parser experiment, workspace, CI, AGENTS.md | Tree-sitter vs SwiftSyntax decided by tests on modern syntax fixtures |
| 1 | Ch 2: LLM communication | `scan`, rules IX-SW-001 to 004, JSON output; `MockProvider` | `invarix scan Counter.swift` reports IX-SW-001 with the right range and a reference |
| 2 | Ch 3–4: tools, ReAct | `diagnose` with grouping; first end-to-end `migrate` on a tiny package, human approves each change; `invarix mcp` read-only | One evaluation package migrated to zero diagnostics with all gates green |
| 3 | Ch 5: knowledge, callbacks | Reference catalog, skills, suppression gate with approval flow | Every change and finding cites a source; suppressions blocked unless approved |
| 4 | Ch 6–7: memory, planning, reflection | Sessions and resume, context budgeting, per-target plan, `audit` writes AUDIT.md | A multi-module package migrated across several sessions |
| 5 | Ch 8: skills, execution | Multi-module ordering (leaf modules first), Xcode projects via Apple's MCP server | A target of a real Xcode project migrated under supervision |
| 6 | Ch 9: multi-agent | Independent reviewer with its own context reviewing the final diff | Reviewer findings attached to the migration summary |
| 7 | Ch 10: evaluation | Evaluation suite and metrics dashboard; Invarix agent vs Claude Code + MCP | Regressions caught in CI; comparison published |
| 8 | — | Second domain (compiler testing) on the same runtime | Runtime unchanged; no Swift dependency in `invarix-agent` |

LSP, editor extensions, SARIF and baselines come after milestone 5, when the migration loop is proven.

## Open questions

These decisions are still open; each becomes an ADR once settled.

- [ ] **Parser:** Tree-sitter grammar or a SwiftSyntax helper binary? Decide by the milestone 0 experiment on modern concurrency syntax (`sending`, `nonisolated` variants, `@concurrent`).
- [ ] **Diagnostic capture:** serialized diagnostics, a JSON output mode, or text parsing? Check what current `swiftc` and `xcodebuild` actually offer.
- [ ] **Checkpoints:** git stash, a scratch worktree, or file snapshots under `.invarix/`? Must never touch the user's own uncommitted changes.
- [ ] **Agent view:** does the agent see raw diagnostics, only grouped ones, or groups plus the raw members on request?
- [ ] **Edit format:** unified diff, search-and-replace blocks, or whole-file rewrites for small files? Pick what models produce most reliably; measure it.
- [ ] **Swift 6 switch:** does Invarix flip the target's language mode itself after a clean run, or only recommend it?
- [ ] **First real provider:** Anthropic or Ollama first? Ollama matches local-first; Anthropic gives a stronger baseline sooner.
- [ ] **License:** MIT, Apache-2.0, or both (common for Rust)?
- [ ] **Name check:** search GitHub, Homebrew, npm and domains for "Invarix" before the first public commit.
- [ ] **Employment terms:** confirm the side-project clause allows publishing tooling in your work area.
