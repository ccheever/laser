#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
out="$CARGO_TARGET_DIR/xtc/transport/sweep"
mkdir -p "$out"
"$LASER" --version | grep -F "git=$K_PIN"
test "$#" -gt 0 || { echo 'supply changed transport K stems' >&2; exit 2; }
for name do
    if python3 -B transport/oracle/receipts.py current "$name"; then
        echo "$name inputs match the saved sweep"
        continue
    fi
    rm -f "$out/$name.tsv"
    rc=0
    kmutate "transport/$name.lsrk" --root . --fast "./transport/check.sh fast $name" \
        --run './transport/check.sh mutate' --max 40 --jobs 2 --seed 1 \
        --out "$out/$name.tsv" > "$out/$name.log" 2>&1 || rc=$?
    cat "$out/$name.log"
    test "$rc" -le 1 || exit "$rc"
    test -s "$out/$name.tsv" || exit 1
    python3 -B transport/oracle/receipts.py record "$name" "$out/$name.tsv"
done
