#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/runindex_fixture.py")
cp "$g/oracle/base/runindex.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/runindex.rs" -o "$out/runindex"
RUNINDEX_ABI="$out/shared/runindex-abi/runindex_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/runindex_client.rs" -Lnative="$out/shared" -lstatic=runindex -o "$out/runindex-client"
cd "$out"
./runindex > runindex-rust.txt 2> runindex-input.txt
cmp "$g/oracle/base/runindex-input.txt" runindex-input.txt
cmp "$g/oracle/base/runindex.txt" runindex-rust.txt
./runindex-client > runindex-k.txt
cmp runindex-rust.txt runindex-k.txt
for fault in skip replace; do
    GC_RUNINDEX_CONTROL="$fault" ./runindex-client > "runindex-$fault.txt"
    if cmp -s runindex-rust.txt "runindex-$fault.txt"; then
        echo "accepted runindex $fault" >&2
        exit 1
    fi
    echo "refused runindex $fault"
done
