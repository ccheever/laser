#!/usr/bin/env bash
set -euo pipefail
export WINDOWS_TYPES="$(cd .. && pwd)/types.lsrk"
work="$CARGO_TARGET_DIR/webwindows-mutate"
mkdir -p "$work"
export TMPDIR="$work" CARGO_TARGET_DIR="$work/target"
for path in ${@:-*.lsrk}; do
    echo "Testing $path"
    kmutate "$path" --root . --max 1 --timeout 240 --out "$work/$path.tsv" \
      --run 'if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; export CARGO_TARGET_DIR="$TMPDIR/target"; ./check.sh replay' || echo "Inspect $path"
done
