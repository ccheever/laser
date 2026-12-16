#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
out="$CARGO_TARGET_DIR/xtc/storage/sweep"
mkdir -p "$out"
if [ "$#" -eq 0 ]; then set -- $(grep -v "^vendor/" storage/order); fi
for name do
    rc=0
    kmutate "storage/$name.lsrk" --root . --run './storage/check.sh mutate' \
        --max 6 --jobs "${XTC_SWEEP_JOBS:-1}" --seed 1 --out "$out/$name.tsv" > "$out/$name.log" 2>&1 || rc=$?
    cat "$out/$name.log"
    test "$rc" -le 1 && test -f "$out/$name.tsv" && test "$(wc -l < "$out/$name.tsv")" -eq 7 || exit 1
done
