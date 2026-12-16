#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/breaks_fixture.py")
cp "$g/oracle/base/breaks.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/breaks.rs" -o "$out/breaks"
BREAKS_ABI="$out/shared/breaks-abi/breaks_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/breaks_client.rs" -Lnative="$out/shared" -lstatic=breaks -o "$out/breaks-client"
cd "$out"
./breaks > breaks-rust.txt 2> breaks-input.txt
cmp "$g/oracle/base/breaks-input.txt" breaks-input.txt
cmp "$g/oracle/base/breaks.txt" breaks-rust.txt
./breaks-client > breaks-k.txt
cmp breaks-rust.txt breaks-k.txt
for fault in skip replace; do
    GC_BREAKS_CONTROL="$fault" ./breaks-client > "breaks-$fault.txt"
    if cmp -s breaks-rust.txt "breaks-$fault.txt"; then
        echo "accepted breaks $fault" >&2
        exit 1
    fi
    echo "refused breaks $fault"
done
