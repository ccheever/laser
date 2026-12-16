#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export SES_TYPES="$PWD/../types.lsrk"
output="$CARGO_TARGET_DIR/inspect_sweep"
mkdir -p "$output"
limit="${1:-40}"
[[ "$limit" -gt 0 && "$limit" -le 40 ]]
names=(position property style lookup select studio development)
if [[ -n "${2:-}" ]]; then names=("$2"); fi
for name in "${names[@]}"; do
    export INSPECT_FILE="$name"
    code=0
    rm -f "$output/$name.tsv"
    kmutate "$name.lsrk" --root . --jobs 2 --max "$limit" --out "$output/$name.tsv" \
        --fast 'if test -n "$LANE_ROOT"; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/sweep.py "$INSPECT_FILE" fast' \
        --run 'if test -n "$LANE_ROOT"; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/sweep.py "$INSPECT_FILE"' || code=$?
    if ((code>1)); then exit "$code"; fi
    test -s "$output/$name.tsv"
done
