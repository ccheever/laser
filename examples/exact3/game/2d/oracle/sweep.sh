#!/bin/bash
set -eu
if [[ -n "${LANE_ROOT:-}" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
export TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/g2.sweep.XXXXXXXX")"
echo "Tables in $TMPDIR"
status=0
while read -r name; do
    export G2_MODULE="$name.lsrk"
    kmutate "$G2_MODULE" --root . --jobs 2 --timeout 30 --out "$TMPDIR/$name.tsv" \
        --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; ./check.sh mutant' || status=1
done < modules
exit "$status"
