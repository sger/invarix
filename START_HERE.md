# Invarix — Getting Started

Every command, in order, from an empty Mac to the first working vertical slice.
Commands are for macOS with zsh. Lines starting with `#` are comments.

Total setup time: about one hour, plus three Claude Code sessions for milestone 0.

---

## Part 1 — Install the tools (once)

### 1.1 Check what you already have

```bash
xcode-select -p          # should print a path, e.g. /Applications/Xcode.app/Contents/Developer
swift --version          # note the version: it matters for the parser experiment
git --version
brew --version           # Homebrew
code --version           # VS Code command line; if missing: VS Code > Cmd+Shift+P > "Shell Command: Install 'code' command in PATH"
```

### 1.2 Rust

```bash
# Install rustup (official installer). Accept the default option.
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Load it into the current shell (or open a new terminal)
source "$HOME/.cargo/env"

rustup update stable
rustup component add rustfmt clippy

rustc --version          # must be 1.85 or newer (edition 2024)
cargo --version
```

Helper tool used later:

```bash
cargo install cargo-insta     # review snapshot tests: `cargo insta review`
```

### 1.3 GitHub CLI

```bash
brew install gh
gh auth login            # choose GitHub.com, HTTPS, log in with browser
```

### 1.4 Claude Code

```bash
# Native installer (auto-updates)
curl -fsSL https://claude.ai/install.sh | bash
# or with Homebrew (no auto-update):  brew install --cask claude-code

# Open a NEW terminal, then:
claude --version
```

### 1.5 VS Code extensions

```bash
code --install-extension rust-lang.rust-analyzer
code --install-extension swiftlang.swift-vscode
code --install-extension tamasfe.even-better-toml
code --install-extension anthropic.claude-code
```

---

## Part 2 — Name check (5 minutes, before anything is public)

```bash
cargo search invarix
brew search invarix
gh search repos invarix --limit 20
npm view invarix 2>/dev/null || echo "npm: free"
```

Also check `invarix.dev` / `invarix.io` with any domain registrar. If something serious
shows up, stop and pick another name now; renaming later is painful.

---

## Part 3 — Create the repository

### 3.1 Create the folder and put the starter files in it

```bash
mkdir -p ~/Developer
cd ~/Developer

# Unzip the starter kit you downloaded (adjust the path)
unzip ~/Downloads/invarix-starter.zip -d ~/Developer
mv ~/Developer/invarix-starter ~/Developer/invarix
cd ~/Developer/invarix

ls -la
# AGENTS.md  CLAUDE.md  Cargo.toml  README.md  START_HERE.md  rust-toolchain.toml  .gitignore  docs/
```

### 3.2 Add the design document

1. Open the design doc: https://claude.ai/artifact/NqGpqHzaDRQPnAQn5ofKAE
2. Use its **Export** menu (under the doc's name) → **Markdown**.
3. Save it into the repo:

```bash
mv ~/Downloads/"Invarix — Design Specification.md" docs/DESIGN.md
head -5 docs/DESIGN.md   # should start with "# Invarix — Design Specification"
```

The two diagrams export as placeholders; that's fine for the agent. Keep the online doc as
the visual version.

### 3.3 Sanity-check the empty workspace

```bash
cargo metadata --format-version 1 --no-deps > /dev/null && echo "workspace OK"
```

### 3.4 First commit

```bash
git init -b main
# Only if this machine has no global git identity yet:
#   git config user.name  "Your Name"
#   git config user.email "you@example.com"
git config user.name; git config user.email     # check what will be used

git add .
git status               # check: no secrets, no target/
git commit -m "Initial docs and empty Cargo workspace"
```

### 3.5 Private GitHub repository

```bash
gh repo create sger/invarix --private --source=. --remote=origin --push
gh repo view --web       # opens it in the browser
```

Keep it private until the name check, license decision and employment-terms check are done.

---

## Part 4 — Open the project

```bash
code .
```

In VS Code:

- Wait for rust-analyzer to finish indexing (bottom status bar).
- Open Claude Code: Command Palette (`Cmd+Shift+P`) → **Claude Code: Open in New Tab**,
  or run `claude` in the integrated terminal (`` Ctrl+` ``).
- First time only: log in when Claude Code asks.

Claude Code reads `CLAUDE.md`, which imports `AGENTS.md`. Check it loaded by asking:
*"What are the hard rules of this repo?"*

---

## Part 5 — Milestone 0 in three sessions

Rules for every session:

- One task per session. Start a fresh conversation for each (`/clear` in Claude Code).
- Use plan mode (`Shift+Tab` cycles modes in the CLI; the extension has a plan toggle).
  Read the plan, correct it, then approve.
- Review the diff in VS Code's Source Control view before committing.
- **You** commit. Claude Code does not.

### Session 1 — M0.1 Skeleton and CI

Paste this prompt:

```text
Read AGENTS.md, docs/PROGRESS.md and docs/DESIGN.md (sections "Architecture" and
"Core data model" only).

Task: M0.1 only.

1. Create three crates with `cargo new`:
   - crates/invarix-core (lib)
   - crates/invarix-swift (lib), depends on invarix-core
   - crates/invarix-cli (bin), package name invarix-cli, binary name `invarix`
     via a [[bin]] section, depends on invarix-core and invarix-swift
   Each crate inherits edition/rust-version/version from the workspace and has
   `[lints] workspace = true`.
2. invarix-cli: `invarix --version` prints the version, `invarix --help` works.
   Use clap (derive). This is the only new dependency allowed.
3. invarix-core: an empty placeholder module with one documented public type
   `Finding` (fields come later) and one unit test.
4. scripts/check-deps.sh: uses `cargo metadata --format-version 1` and fails with a
   clear message if invarix-core depends on invarix-swift (later also invarix-agent and
   invarix-llm). Make it executable. Prefer python3 or jq for parsing; check which one
   is available and say which you used.
5. .github/workflows/ci.yml on push and pull_request, ubuntu-latest:
   checkout, install stable Rust with rustfmt and clippy, cache, then run:
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   ./scripts/check-deps.sh

Show me the plan first. After implementing, run all validation commands from AGENTS.md
and paste their actual output. Update docs/PROGRESS.md. Suggest a commit message.
Do not commit.
```

Then verify yourself:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
./scripts/check-deps.sh
cargo run -p invarix-cli -- --version

git add -A
git diff --cached --stat
git commit -m "M0.1: workspace skeleton, CLI version, CI and dependency check"
git push
gh run watch             # watch CI; must be green
```

### Session 2 — M0.2 Parser experiment

```text
Read AGENTS.md, docs/PROGRESS.md and the "Deterministic engine" section of
docs/DESIGN.md.

Task: M0.2 only — decide the Swift parser with evidence.

1. Write original Swift fixtures in fixtures/swift/parser/ (one construct per file,
   written from public Swift documentation, no copied code):
   @unchecked Sendable class; nonisolated(unsafe) static var; Task.detached;
   @preconcurrency import; actor with isolated parameter; global actor (@MainActor);
   `sending` parameter and result; nonisolated(nonsending) and @concurrent functions
   (if the local toolchain supports them); async let; task group; checked continuation;
   a typed-throws function; a file with a syntax error; a file with emoji and non-Latin
   identifiers and CRLF line endings.
2. Run `swiftc -parse` on each fixture and record the result as the reference.
   Print `swift --version` in the report.
3. Write an experiment (an integration test in invarix-swift behind a feature flag
   `parser-experiment`, or an example binary) that parses each fixture with the
   `tree-sitter` and `tree-sitter-swift` crates. For each file record: parsed without
   ERROR/MISSING nodes? Are the key constructs identifiable by node kind? Byte ranges
   correct for one chosen node?
4. Write docs/adr/0001-swift-parser.md from docs/adr/0000-template.md with a results
   table (fixture | swiftc | tree-sitter | notes) and a recommendation:
   Tree-sitter, or a small SwiftSyntax helper binary, or Tree-sitter with known gaps.
   Mark it Proposed. I will accept it.

Check the current versions and licenses of the crates before adding them, and report
them. Show me the plan first. Run validation, report actual output, update
docs/PROGRESS.md. Do not commit.
```

Afterwards: read the ADR, change its status to **Accepted** if you agree, then commit:

```bash
git add -A
git commit -m "M0.2: Swift parser experiment and ADR-0001"
git push
```

### Session 3 — M1.1 to M1.4, the first vertical slice

Only after ADR-0001 is accepted. This may take two sessions; that's fine.

```text
Read AGENTS.md, docs/PROGRESS.md, docs/adr/0001-swift-parser.md and the sections
"Core data model", "Deterministic engine" and "CLI and configuration" of
docs/DESIGN.md.

Task: the first vertical slice, M1.1 to M1.4 in docs/ROADMAP.md.

Goal: `invarix scan Counter.swift` and `cat Counter.swift | invarix scan --stdin
--language swift` detect IX-SW-001 (@unchecked Sendable) on this input:

    final class Counter: @unchecked Sendable {
        private var count = 0
        func increment() { count += 1 }
    }

Requirements:
- invarix-core: Source, SourceId, LineIndex (UTF-8 byte offsets to 1-based line/col
  and UTF-16 columns; LF and CRLF), Finding with class Pattern, Severity, Confidence,
  schema_version. proptest for offset round-trips.
- invarix-swift: parser behind a small trait (per ADR-0001), Rule trait, static
  registry, rule IX-SW-001 with metadata. The message must say the annotation moves
  thread-safety responsibility to the implementation and does NOT prove a data race.
  Include a reference to the official Swift migration guide; verify the URL.
- Fixtures: positive, negative (plain Sendable), legitimate use (lock-protected state,
  still reported as a Pattern finding), malformed file (no panic).
- CLI: text output `path:line:col: warning: [IX-SW-001] message`; `--format json`
  with schema_version; logs only on stderr; exit codes 0 none, 1 findings at or above
  --fail-on (default warning for now), 2 usage error, 3 internal error.
- Snapshot tests with insta for text and JSON output; assert_cmd tests for exit codes
  and stdin.

Show me the plan first, split into steps I can review. Run validation after each step.
Update docs/PROGRESS.md and docs/ROADMAP.md checkboxes. Do not commit.
```

Verify the slice yourself:

```bash
mkdir -p /tmp/ix && cat > /tmp/ix/Counter.swift <<'EOF'
final class Counter: @unchecked Sendable {
    private var count = 0
    func increment() { count += 1 }
}
EOF

cargo run -p invarix-cli -- scan /tmp/ix/Counter.swift
echo "exit code: $?"

cat /tmp/ix/Counter.swift | cargo run -p invarix-cli -- scan --stdin --language swift --format json

cargo insta review       # accept snapshots only if the output is right
cargo test --workspace
```

Commit:

```bash
git add -A
git commit -m "M1: first vertical slice — scan detects IX-SW-001 (text and JSON)"
git push
```

---

## Part 6 — Every session after that

```bash
cd ~/Developer/invarix
git pull
git status               # start clean
claude                   # or the VS Code panel
```

Prompt:

```text
Read AGENTS.md and docs/PROGRESS.md. Do the next action only. Plan first.
```

After the session:

```bash
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && ./scripts/check-deps.sh
git add -A && git commit -m "<message Claude suggested, edited by you>" && git push
```

---

## Troubleshooting

| Problem | Fix |
| --- | --- |
| `claude: command not found` after install | Open a new terminal; if still missing, see https://code.claude.com/docs/en/troubleshoot-install.md |
| `cargo metadata` fails on an empty workspace | `members` must be `[]` until the first `cargo new`; a `crates/*` glob with no crates fails |
| rust-analyzer shows nothing | The workspace has no crates until session 1; that's expected |
| `edition 2024` error | `rustup update stable` (needs Rust 1.85+) |
| CI red on fmt only | `cargo fmt --all`, commit again |
| Claude Code tries to commit | Say no; remind it of CLAUDE.md |
