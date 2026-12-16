#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export WINDOWS_TYPES="$(cd .. && pwd)/types.lsrk"
export WINDOWS_SHARED="$(cd ../shared && pwd)"
export WINDOWS_FACTS="$(cd ../facts && pwd)"
work="$CARGO_TARGET_DIR/webwindows-mutate"
mkdir -p "$work"
export TMPDIR="$work"
python3 -B oracle/pilot.py
if [ "$#" = 0 ]; then set -- *.lsrk; fi
for path in "$@"; do
    export MUTANT_FILE="$path"
    echo "Testing $path"
    python3 -B oracle/mutation_report.py stamp "$path" > "$work/$path.inputs"
    : > "$work/$path.rejected"
    : > "$work/$path.invalid"
    rm -f "$work/$path.tsv"
    kmutate "$path" --root . --max 40 --jobs 2 --timeout 900 --out "$work/$path.tsv" \
       --fast 'python3 -B oracle/probe.py "$MUTANT_FILE" quick' \
       --run 'python3 -B oracle/probe.py "$MUTANT_FILE" all' || {
        test -s "$work/$path.tsv" && grep -iq survived "$work/$path.tsv" || exit 1
    }
    if [ -s "$work/$path.invalid" ]; then cat "$work/$path.invalid"; exit 1; fi
    python3 -B oracle/mutation_report.py archive "$work" "$path"
done
