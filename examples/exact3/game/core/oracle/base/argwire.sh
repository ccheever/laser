#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
WIRE_ABI="$out/shared/argwire-abi/argwire_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$g/oracle/base/argwire.rs" -Lnative="$out/shared" -lstatic=argwire -o "$out/check-wire"
cd "$out"
./check-wire 2> >(tee wire-native.log >&2) | node "$g/oracle/base/argwire.mjs" | tee wire-wasm.log
for fault in skip replace; do
    if GC_WIRE_CONTROL="$fault" ./check-wire > /dev/null 2>"wire-$fault.log"; then
        echo "accepted wire $fault" >&2
        exit 1
    fi
    grep -q '^Mismatch at ' "wire-$fault.log"
    echo "refused wire $fault"
done
