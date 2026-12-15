#!/usr/bin/env bash
set -euo pipefail
ulimit -c 0
export LA_WASM_CLANG=clang LASER_WASM_CC="$PWD/oracle/wasm-cc.sh"
testfile="shared/${1}_tests.lsrk"
if [[ $1 = entries ]]; then
    file=$(mktemp "$TMPDIR/entries_XXXXXXXX.lsrk")
    trap 'rm -f "$file"' EXIT
    cat vendor/base/table.lsrk core/map.lsrk shared/entries.lsrk "$testfile" > "$file"
    testfile=$file
elif [[ $1 = constructors ]]; then
    file=$(mktemp shared/make_XXXXXXXX.lsrk)
    trap 'rm -f "$file"' EXIT
    cat "$testfile" shared/constructors.lsrk > "$file"
    testfile=$file
elif [[ $1 = layout_callbacks ]]; then
    file=$(mktemp "$TMPDIR/measure.XXXXXXXX.lsrk")
    trap 'rm -f "$file"' EXIT
    cat shared/layout_callbacks.lsrk "$testfile" > "$file"
    testfile=$file
fi
"$LASER" test "$testfile" --target=native64 --json
if [[ $1 = pages || $1 = cache || $1 = patches || $1 = tree || $1 = frames || $1 = solvers || $1 = styles || $1 = factories || $1 = receipts || $1 = layout_job || $1 = fields ]]; then
    "$LASER" build "$testfile" --target=wasm32 --release --lean -o "$TMPDIR/guards.wasm"
    node oracle/guards.mjs "$TMPDIR/guards.wasm" "$1"
fi
