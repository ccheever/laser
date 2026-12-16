#!/bin/sh
set -eu
cd "$(dirname "$0")"
out="$CARGO_TARGET_DIR/sources-shared/sample"
mkdir -p "$out"
test "$#" -gt 0
for m do
    test -f "$m.lsrk"
    full="python3 -B replay.py $m native"
    if test "$m" = saved; then full="python3 -B guard.py && $full"; fi
    if test "$m" = faces; then full="python3 -B corner.py && $full"; fi
    kmutate "$m.lsrk" --root . --max 40 --jobs 2 --timeout 180 \
        --fast "python3 -B replay.py $m fast" --run "$full" \
        --out "$out/$m.tsv" || { test -s "$out/$m.tsv" && grep -q SURVIVED "$out/$m.tsv" || exit 1; }
done
