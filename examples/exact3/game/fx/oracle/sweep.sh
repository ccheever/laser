#!/bin/bash
set -eu
export TMPDIR="$CARGO_TARGET_DIR/fx-mutations" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR" oracle/sweeps
for f in "$@"; do
    export FX_FILE="$f"
    kmutate "$f" --root . --run 'if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 oracle/sweep.py' --jobs "${FX_JOBS:-3}" --out "oracle/sweeps/${f%.lsrk}.tsv" || {
        test -s "oracle/sweeps/${f%.lsrk}.tsv" || exit 2
    }
done
