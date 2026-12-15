#!/usr/bin/env bash
set -u
status=0
if [[ -f "${LANE_ROOT:-}/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/packages-mutations"
mkdir -p "$TMPDIR"
for file in "$@"; do
    kmutate "$file.lsrk" --root . --max "${LIMIT:-4}" --timeout "${SWEEP_TIMEOUT:-100}" --seed 1024 \
        --out "$TMPDIR/$file.tsv" \
        --run 'if [ -f "${LANE_ROOT:-}/lane-env.sh" ]; then . "$LANE_ROOT/lane-env.sh"; fi
               CARGO_TARGET_DIR="$TMPDIR/target" ./check.sh replay' >"$TMPDIR/$file.log" 2>&1 || status=1
    cat "$TMPDIR/$file.log"
done
exit "$status"
