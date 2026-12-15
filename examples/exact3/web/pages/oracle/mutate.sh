#!/usr/bin/env bash
set -euo pipefail
export PAGES_SHARED="$(cd .. && pwd)/types.lsrk"
export PAGES_MUTATION_DIR="$TMPDIR/mutation-work"
mkdir -p "$PAGES_MUTATION_DIR"
for f in *.lsrk; do
    kmutate "$f" --root . --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; export TMPDIR="$PAGES_MUTATION_DIR"; python3 -B oracle/check.py replay' --max "${KMUTATE_MAX:-1}" --timeout 2400 --out "$TMPDIR/$f.tsv"
done
