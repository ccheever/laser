#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
export CP_SCHEMA="$(realpath ../types.lsrk)"
export TMPDIR="$CARGO_TARGET_DIR/clocks"
mkdir -p "$TMPDIR"
python3 -B oracle/loans.py
for file in timers format live_time; do
    dest="$TMPDIR/$file.tsv"
    rm -f "$dest"
    kmutate "$file.lsrk" --root . --jobs 2 --seed 41 --max 40 --run 'python3 -B oracle/mutant.py' --out "$dest" || test -s "$dest"
done
python3 -B oracle/survivors.py
