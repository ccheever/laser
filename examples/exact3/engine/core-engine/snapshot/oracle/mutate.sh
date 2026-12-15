#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -eu
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/snapshot"
export CE_TYPES="$(realpath ../types.lsrk)"
mkdir -p "$TMPDIR"
for part in "$@"; do
    n=8
    if [[ $part == index || $part == harness || $part == code || $part == helpers || $part == viewport ]]; then n=40; fi
    rm -f "$TMPDIR/$part.tsv"
    kmutate "$part.lsrk" --root . --max "$n" \
        --run "if [ -n \"\$LANE_ROOT\" ]; then . \"\$LANE_ROOT/lane-env.sh\"; fi; ./check.sh test $part" \
        --out "$TMPDIR/$part.tsv" || test -s "$TMPDIR/$part.tsv"
done
python3 -B oracle/report_mutations.py "$@"
