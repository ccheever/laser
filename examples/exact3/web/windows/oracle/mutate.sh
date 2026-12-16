#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export WINDOWS_TYPES="$(cd .. && pwd)/types.lsrk"
export WINDOWS_SHARED="$(cd ../shared && pwd)"
export WINDOWS_FACTS="$(cd ../facts && pwd)"
work="$CARGO_TARGET_DIR/webwindows-mutate"
mkdir -p "$work"
export TMPDIR="$work" CARGO_TARGET_DIR="$work/target"
result=0
for path in ${@:-*.lsrk}; do
    echo "Testing $path"
    kmutate "$path" --root . --max 1 --timeout 600 --out "$work/$path.tsv" \
      --run 'if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; export CARGO_TARGET_DIR="$TMPDIR/target"; ./check.sh replay' || result=1
done
if [ "$#" = 0 ]; then python3 -B oracle/mutation_report.py "$work"; fi
exit "$result"
