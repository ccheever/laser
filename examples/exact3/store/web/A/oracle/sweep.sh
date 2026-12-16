#!/usr/bin/env bash
set -eu
if [[ -f ${LANE_ROOT:-}/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
export A_ROOT=$PWD
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")/web_a"
mkdir -p "$TMPDIR"
python3 -B oracle/check.py prefix
if [[ $# == 0 ]]; then set -- crc eight format header manifest layout slot heads work; fi
status=0
for f in "$@"; do
    echo "$f"
    report="$TMPDIR/$f.tsv"
    rm -f "$report"
    code=0
    kmutate "$f.lsrk" --root . --out "$report" --run "python3 -B oracle/fault.py $f" || code=$?
    if [[ $code -gt 1 ]] || ! python3 -B oracle/sweep.py "$report"; then status=1; fi
done
exit "$status"
