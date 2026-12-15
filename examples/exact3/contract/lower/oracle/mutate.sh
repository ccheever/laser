#!/usr/bin/env bash
set -e
if [[ -n $LANE_ROOT && -f $LANE_ROOT/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
out=$(mktemp -d "$CARGO_TARGET_DIR/lower-mutations.XXXXXXXX")
export TMPDIR="$out"
echo "$out"
if [ "$#" -eq 0 ]; then set -- identity operand bytes error warning_rank style_names style_table; fi
for part in "$@"; do
    echo "$part"
    kmutate "foundation/$part.lsrk" --root . --out "$out/$part.tsv" --jobs 1 \
        --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutation.py '"$part" \
        >"$out/$part.log" 2>&1 || { tail -8 "$out/$part.log" | cut -c1-200; test -e "$out/$part.tsv" || exit 1; }
    tail -3 "$out/$part.log" | cut -c1-200
done
