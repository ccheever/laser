#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
out="$CARGO_TARGET_DIR/xtc/sweep"
mkdir -p "$out"
test "$#" -gt 0 || { echo 'Specify changed payload stems, e.g. walk' >&2; exit 2; }
for name do
    case "$name" in *[!a-z0-9_]*|'') exit 2;; esac
    rc=0
    kmutate "payload/$name.lsrk" --root . --fast 'python3 -B oracle/fast.py' \
        --run './check.sh mutate && ./check.sh replay' \
        --max 40 --jobs 2 --seed 1 --out "$out/$name.tsv" > "$out/$name.log" 2>&1 || rc=$?
    cat "$out/$name.log"
    test "$rc" -le 1 && test -s "$out/$name.tsv" || exit 1
    awk 'END {exit !(NR>1 && NR<=41)}' "$out/$name.tsv"
done
