#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
sed -n '/^use exact_game_core::\*;/,/^fn sim(order:/ { /^fn sim(order:/!p; }' core/tests/hints.rs > "$out/hinted.rs"
cp "$g/oracle/base/change.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/change.rs" -o "$out/change"
CHANGE_ABI="$out/shared/change-abi/change_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/change_client.rs" -Lnative="$out/shared" -lstatic=change -o "$out/change-client"
cd "$out"
./change > change-rust.txt
cmp "$g/oracle/base/change.txt" change-rust.txt
./change-client > change-k.txt
cmp change-rust.txt change-k.txt
for fault in skip replace; do
    GC_CHANGE_CONTROL="$fault" ./change-client > "change-$fault.txt"
    if cmp -s change-rust.txt "change-$fault.txt"; then
        echo "accepted change $fault" >&2
        exit 1
    fi
    echo "refused change $fault"
done
