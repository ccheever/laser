#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
export CP_SCHEMA="$(cd .. && pwd)/types.lsrk"
export TMPDIR="$CARGO_TARGET_DIR/clocks"
mkdir -p "$TMPDIR"
python3 -B oracle/loans.py
if [[ "$#" == 0 ]]; then set -- live_time timers format; fi
for file in "$@"; do
    case "$file" in live_time|timers|format) ;; *) exit 2 ;; esac
    dest="$TMPDIR/$file.tsv"
    rm -f "$dest"
    export CP_MUTATION_LOG="$TMPDIR/$file-digests"
    mkdir -p "$CP_MUTATION_LOG"
    find "$CP_MUTATION_LOG" -type f -delete
    kmutate "$file.lsrk" --root . --jobs 2 --seed 41 --max 40 --fast "python3 -B oracle/mutant.py $file" --run 'python3 -B oracle/mutant.py' --out "$dest" || test -s "$dest"
done
python3 -B oracle/survivors.py "$@"
