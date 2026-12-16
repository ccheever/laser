#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/world-mutations"
mkdir -p "$TMPDIR" oracle/sweeps
for f in "$@"; do
    out="oracle/sweeps/$f.tsv"
    export WORLD_MODULE="$f"
    prefix='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi;'
    code=0
    kmutate "$f.lsrk" --root . --seed 17 --max 40 --jobs 2 \
        --fast "$prefix ./check.sh fast \"\$WORLD_MODULE\"" \
        --run "$prefix ./check.sh replay" --out "$out.tmp" || code=$?
    if [[ $code != 0 ]]; then
        [[ $code == 1 ]] && grep -q SURVIVED "$out.tmp" || exit "$code"
    fi
    if grep -q $'\ttimeout\t' "$out.tmp"; then exit 1; fi
    mv "$out.tmp" "$out"
    python3 -B oracle/controls/sweep_identity.py "$f"
done
