#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
out="$CARGO_TARGET_DIR/xtc/storage/sweep"
mkdir -p "$out"
test "$#" -gt 0 || { echo 'Specify the changed file stems.' >&2; exit 2; }
for name do
    test -f "storage/oracle/fixed/$name.lsrk"
    rc=0
    kmutate "storage/$name.lsrk" --root . \
        --fast "python3 -B storage/oracle/fixed.py $name" \
        --run "python3 -B storage/oracle/fixed.py $name --full && ./storage/check.sh mutate" \
        --max 40 --jobs 2 --seed 1 --out "$out/$name.tsv" > "$out/$name.log" 2>&1 || rc=$?
    cat "$out/$name.log"
    test "$rc" -le 1 && test -s "$out/$name.tsv" || exit 1
done
