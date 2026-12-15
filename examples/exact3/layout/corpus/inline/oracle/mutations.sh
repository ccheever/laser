#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -u
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/layout-corpus-inline/audit"
mkdir -p "$TMPDIR"
ulimit -c 0
status=0
for module in "$@"; do
    kmutate "$module.lsrk" --root . --max 12 --jobs 1 --seed 1186 \
        --run 'python3 -B oracle/mutant.py' --out "$TMPDIR/$module.tsv" || status=$?
done
exit "$status"
