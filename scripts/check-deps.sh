#!/usr/bin/env bash
# Enforces the architecture boundary (AGENTS.md hard rule 1): the generic runtime crates
# must never depend on the Swift application crates, directly or transitively, through
# any dependency kind (normal, dev or build).
#
# Reads `cargo metadata --format-version 1` and walks the resolved dependency graph.
# Crates that do not exist yet are skipped, so rules for future crates activate
# automatically when those crates are created.
set -euo pipefail

if ! command -v cargo >/dev/null 2>&1; then
    echo "check-deps: ERROR: cargo not found on PATH" >&2
    exit 2
fi
if ! command -v python3 >/dev/null 2>&1; then
    echo "check-deps: ERROR: python3 not found on PATH" >&2
    exit 2
fi

metadata_file="$(mktemp)"
trap 'rm -f "$metadata_file"' EXIT

if ! cargo metadata --format-version 1 --quiet >"$metadata_file"; then
    echo "check-deps: ERROR: 'cargo metadata' failed" >&2
    exit 2
fi

python3 - "$metadata_file" <<'PY'
import json
import sys

# Generic runtime crates and the application crates they must never reach.
GENERIC = ["invarix-core", "invarix-agent", "invarix-llm"]
FORBIDDEN = ["invarix-swift", "invarix-migrate"]

with open(sys.argv[1], encoding="utf-8") as f:
    meta = json.load(f)

workspace = set(meta["workspace_members"])
packages = {p["id"]: p for p in meta["packages"]}
name_of = {pid: p["name"] for pid, p in packages.items()}
graph = {node["id"]: [d["pkg"] for d in node["deps"]] for node in meta["resolve"]["nodes"]}

def workspace_id(name):
    for pid in workspace:
        if name_of[pid] == name:
            return pid
    return None

def find_path(start, target):
    """Breadth-first search; returns the dependency path as names, or None."""
    queue = [[start]]
    seen = {start}
    while queue:
        path = queue.pop(0)
        for dep in sorted(graph.get(path[-1], []), key=lambda d: name_of[d]):
            if dep in seen:
                continue
            if dep == target:
                return [name_of[p] for p in path + [dep]]
            seen.add(dep)
            queue.append(path + [dep])
    return None

checked = []
violations = []
for generic in GENERIC:
    gid = workspace_id(generic)
    if gid is None:
        continue
    checked.append(generic)
    for forbidden in FORBIDDEN:
        fid = workspace_id(forbidden)
        if fid is None:
            continue
        path = find_path(gid, fid)
        if path is not None:
            violations.append((generic, forbidden, path))

for generic, forbidden, path in violations:
    print(
        f"check-deps: ERROR: architecture boundary violated: {generic} depends on "
        f"{forbidden} (path: {' -> '.join(path)}). "
        f"Generic crates ({', '.join(GENERIC)}) must never depend on "
        f"{', '.join(FORBIDDEN)}. See AGENTS.md hard rule 1.",
        file=sys.stderr,
    )

if violations:
    sys.exit(1)

print(f"check-deps: OK (checked: {', '.join(checked) or 'none'})")
PY
