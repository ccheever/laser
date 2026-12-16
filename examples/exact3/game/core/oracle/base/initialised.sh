#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/initialised_fixture.py")
cp "$g/oracle/base/initialised.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/initialised.rs" -o "$out/initialised"
INITIALISED_ABI="$out/shared/initialised-abi/initialised_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/initialised_client.rs" -Lnative="$out/shared" -lstatic=initialised -o "$out/initialised-client"
cd "$out"
./initialised > initialised-rust.txt 2> initialised-input.txt
cmp "$g/oracle/base/initialised-input.txt" initialised-input.txt
cmp "$g/oracle/base/initialised.txt" initialised-rust.txt
./initialised-client > initialised-k.txt
cmp initialised-rust.txt initialised-k.txt
for fault in skip replace; do
    GC_INITIALISED_CONTROL="$fault" ./initialised-client > "initialised-$fault.txt"
    if cmp -s initialised-rust.txt "initialised-$fault.txt"; then
        echo "accepted initialised $fault" >&2
        exit 1
    fi
    echo "refused initialised $fault"
done
