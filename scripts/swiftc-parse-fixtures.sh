#!/usr/bin/env bash
# Reference run for the parser experiment (M0.2, docs/adr/0001-swift-parser.md).
#
# Runs `swiftc -parse` (syntax only: no type checking, no import resolution) on every
# fixture in fixtures/swift/parser/ in sorted order and prints one line per file.
# Exit status is 0 when every file was processed, whatever the per-file results.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
dir="$root/fixtures/swift/parser"

if ! command -v swiftc >/dev/null 2>&1; then
    echo "swiftc-parse-fixtures: ERROR: swiftc not found on PATH" >&2
    exit 2
fi

swift --version 2>&1
echo

shopt -s nullglob
files=("$dir"/*.swift)
if [ "${#files[@]}" -eq 0 ]; then
    echo "swiftc-parse-fixtures: ERROR: no fixtures in $dir" >&2
    exit 2
fi

for file in "${files[@]}"; do
    name="$(basename "$file")"
    set +e
    output="$(swiftc -parse "$file" 2>&1)"
    status=$?
    set -e
    if [ "$status" -eq 0 ]; then
        echo "$name: ok"
    else
        first="$(printf '%s\n' "$output" | grep -m1 'error:' | sed "s|$dir/||")"
        echo "$name: error (exit $status) ${first}"
    fi
done
