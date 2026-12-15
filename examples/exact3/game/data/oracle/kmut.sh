#!/bin/bash
# The kmutate command: join the K in this copy, replay the committed Rust
# vectors (oracle/golden.txt) and run every K test on native64. It needs
# only LASER and the crate directory, so each mutant copy runs it alone.
set -euo pipefail
cd "$(dirname "$0")/.."
export S="$(mktemp -d "${TMPDIR:-/tmp}/gd-kmut.XXXXXX")"
trap 'rm -rf "$S"' EXIT
python3 oracle/base.py > "$S/gd.lsrk"
cat $(cat modules) >> "$S/gd.lsrk"
cp oracle/golden.txt "$S/vectors.txt"
PYTHONDONTWRITEBYTECODE=1 python3 oracle/replay.py > /dev/null
cat "$S/gd.lsrk" tests/*.lsrk "$S/replay.lsrk" > "$S/suite.lsrk"
out="$("$LASER" test "$S/suite.lsrk" --target=native64 2>&1)" || { printf '%s\n' "$out" | grep -E 'FAIL|error|Error' | head -5; exit 1; }
printf '%s\n' "$out" | tail -1
printf '%s\n' "$out" | grep -Eq '^[^ ]*.*: ([0-9]+)/\1 passed' || { printf '%s\n' "$out" | tail -3; exit 1; }
