#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$g/oracle/base/arguments.rs" -o "$out/arguments"
ARGS_ABI="$out/shared/arguments-abi/arguments_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/arguments_client.rs" -Lnative="$out/shared" -lstatic=arguments -o "$out/arguments-client"
cd "$out"
./arguments > arguments-rust.txt
cmp "$g/oracle/base/arguments.txt" arguments-rust.txt
./arguments-client > arguments-k.txt
cmp arguments-rust.txt arguments-k.txt
for fault in skip replace; do
    GC_ARGS_CONTROL="$fault" ./arguments-client > "arguments-$fault.txt"
    if cmp -s arguments-rust.txt "arguments-$fault.txt"; then
        echo "accepted argument $fault" >&2
        exit 1
    fi
    echo "refused argument $fault"
done
