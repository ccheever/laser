#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/loadcontent_fixture.py")
cp "$g/oracle/base/loadcontent.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/loadcontent.rs" -o "$out/loadcontent"
LOADCONTENT_ABI="$out/shared/loadcontent-abi/loadcontent_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/loadcontent_client.rs" -Lnative="$out/shared" -lstatic=loadcontent -o "$out/loadcontent-client"
cd "$out"
./loadcontent > loadcontent-rust.txt 2> loadcontent-input.txt
cmp "$g/oracle/base/loadcontent-input.txt" loadcontent-input.txt
cmp "$g/oracle/base/loadcontent.txt" loadcontent-rust.txt
./loadcontent-client > loadcontent-k.txt
cmp loadcontent-rust.txt loadcontent-k.txt
for fault in skip replace; do
    GC_LOADCONTENT_CONTROL="$fault" ./loadcontent-client > "loadcontent-$fault.txt"
    if cmp -s loadcontent-rust.txt "loadcontent-$fault.txt"; then
        echo "accepted loadcontent $fault" >&2
        exit 1
    fi
    echo "refused loadcontent $fault"
done
