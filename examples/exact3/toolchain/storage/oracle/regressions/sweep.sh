#!/bin/sh
set -eu
cd "$(dirname "$0")/../../.."
out="$CARGO_TARGET_DIR/xtc/storage/sweep"
mkdir -p "$out" "$CARGO_TARGET_DIR/xtc/storage/tmp"
export TMPDIR="$CARGO_TARGET_DIR/xtc/storage/tmp"
for name do
    test -f "storage/oracle/regressions/$name.jsonl"
    rc=0
    kmutate "storage/$name.lsrk" --root . \
        --fast "python3 -B storage/oracle/regressions.py $name" \
        --run "python3 -B storage/oracle/regressions.py $name --full && ./storage/check.sh mutate" \
        --max 40 --jobs 2 --seed 1 --out "$out/$name.tsv" > "$out/$name.log" 2>&1 || rc=$?
    cat "$out/$name.log"
    test "$rc" -le 1 && test "$(wc -l < "$out/$name.tsv")" -eq 41 || exit 1
done
