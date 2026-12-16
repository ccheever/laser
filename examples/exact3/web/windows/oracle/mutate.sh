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
status=0
for path in "$@"; do
    export MUTANT_FILE="$path"
    echo "Testing $path"
    folder="$work/input/$path.dir"
    python3 -B oracle/mutation_report.py stamp "$path" "$folder" > "$work/$path.inputs"
    : > "$work/$path.rejected"
    : > "$work/$path.invalid"
    rm -f "$work/$path.tsv"
    kmutate "$folder/$path" --root "$folder" --max 40 --jobs 2 --timeout 900 --out "$work/$path.tsv" \
       --fast 'python3 -B probe.py "$MUTANT_FILE" quick' \
       --run 'python3 -B probe.py "$MUTANT_FILE" all' || {
        test -s "$work/$path.tsv" && grep -iq survived "$work/$path.tsv" || { status=1; continue; }
    }
    if [ -s "$work/$path.invalid" ]; then cat "$work/$path.invalid"; status=1; continue; fi
    python3 -B oracle/mutation_report.py archive "$work" "$path"
done
exit "$status"
