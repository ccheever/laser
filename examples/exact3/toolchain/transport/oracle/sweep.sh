#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
out="$CARGO_TARGET_DIR/xtc/transport/sweep"
mkdir -p "$out"
if [ "$#" -eq 0 ]; then set -- $(cat transport/order); fi
for name do
    rc=0
    kmutate "transport/$name.lsrk" --root . --run './transport/check.sh mutate' \
        --max 6 --jobs 1 --seed 1 --out "$out/$name.tsv" > "$out/$name.log" 2>&1 || rc=$?
    cat "$out/$name.log"
    test "$rc" -le 1 && test "$(wc -l < "$out/$name.tsv")" -eq 7 || exit 1
done
