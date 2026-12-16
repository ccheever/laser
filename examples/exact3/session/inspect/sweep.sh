#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
export SES_TYPES="$PWD/../types.lsrk"
export CARGO_TARGET_DIR="$CARGO_TARGET_DIR/inspect_sweep"
mkdir -p "$CARGO_TARGET_DIR"
work=$(mktemp -d "$CARGO_TARGET_DIR/source-XXXXXXXX")
cp -R . "$work/"
names=(position select studio style lookup property development)
if [[ -n "${2:-}" ]]; then names=("$2"); fi
for name in "${names[@]}"; do
    kmutate "$work/$name.lsrk" --root "$work" --max "${1:-40}" --out "$CARGO_TARGET_DIR/$name.tsv" \
        --run 'if test -n "$LANE_ROOT"; then . "$LANE_ROOT/lane-env.sh"; export CARGO_TARGET_DIR="$CARGO_TARGET_DIR/inspect_sweep"; fi; python3 -B oracle/sweep.py'
done
