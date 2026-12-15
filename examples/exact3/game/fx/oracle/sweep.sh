#!/bin/bash
set -eu
export TMPDIR="$CARGO_TARGET_DIR/fx-mutations" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR" oracle/sweeps
for f in "$@"; do
    export FX_FILE="$f"
    report=$(mktemp "$TMPDIR/report.XXXXXXXX")
    kmutate "$f" --root . --run 'if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 oracle/sweep.py' \
        --jobs "${FX_JOBS:-2}" --out "$report" || test -s "$report"
    if grep -q $'\ttimeout\t' "$report"; then exit 2; fi
    mv "$report" "oracle/sweeps/${f%.lsrk}.tsv"
done
