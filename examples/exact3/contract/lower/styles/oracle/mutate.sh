#!/usr/bin/env bash
set -eu
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
cd "$(dirname "$0")/../.."
out=$(mktemp -d "$CARGO_TARGET_DIR/lower-style-mutations.XXXXXXXX")
export TMPDIR="$out"
echo "$out"
if [ "$#" -eq 0 ]; then set -- fields words class shorthands states lengths type_tokens keyframes sides template branches computed literals text_box timeline trim_policy columns font decoration state_choices fold_budget fold_math fold_values fold_scope fold; fi
for part in "$@"; do
    echo "$part"
    kmutate "styles/$part.lsrk" --root . --out "$out/$part.tsv" --jobs 1 \
        --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B styles/oracle/portable_mutant.py '"$part" \
        >"$out/$part.log" 2>&1 || { tail -8 "$out/$part.log" | cut -c1-200; test -e "$out/$part.tsv" || exit 1; }
    tail -3 "$out/$part.log" | cut -c1-200
done
