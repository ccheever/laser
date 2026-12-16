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
    kmutate "$f.lsrk" --root . --out "$TMPDIR/$f.tsv" --run "python3 -B oracle/fault.py $f" || status=1
done
exit "$status"
