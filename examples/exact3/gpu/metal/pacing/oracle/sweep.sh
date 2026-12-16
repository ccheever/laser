#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
./check.sh build
export TMPDIR="$CARGO_TARGET_DIR/metal_pacing"
for key in "$@"; do
    case "$key" in
        slot) module=gm_pacing ;;
        owner) module=gm_pacing_owner ;;
        cell) module=gm_pacing_store ;;
        jobs) module=gm_pacing_jobs ;;
        device) module=gm_pacing_device ;;
        *) exit 2 ;;
    esac
    python3 oracle/focus.py "$key"
    root="$TMPDIR/sweep-$key"
    fast=cases
    if [[ $key == owner || $key == slot ]]; then fast=fast; fi
    rm -f "$TMPDIR/$module.tsv"
    code=0
    kmutate "$root/$module.lsrk" --root "$root" --max 40 --jobs 2 \
        --fast '"$LASER" test '"$fast"'.lsrk --json' \
        --run '"$LASER" test cases.lsrk --json' --out "$TMPDIR/$module.tsv" || code=$?
    if [[ $code != 0 ]]; then
        # kmutate also returns 1 for a completed sweep with survivors.
        [[ $code == 1 && -s "$TMPDIR/$module.tsv" ]] && grep -q SURVIVED "$TMPDIR/$module.tsv" || exit "$code"
    fi
    python3 oracle/focus.py "$key" "$TMPDIR/$module.tsv"
done
