@AGENTS.md

## Claude Code specifics

- Start each task in plan mode and wait for approval before editing.
- Never run `git commit`, `git push` or any destructive git command. The owner commits.
- Use `cargo insta review` output only to report snapshot changes; let the owner accept them.
