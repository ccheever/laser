#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
sed -n '/^use exact_game_core::\*;/,/^}$/p' core/tests/present_cost.rs > "$out/field.rs"
cp "$g/oracle/base/declaration.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/declaration.rs" -o "$out/declaration"
DECL_ABI="$out/shared/declaration-abi/declaration_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/declaration_client.rs" -Lnative="$out/shared" -lstatic=declaration -o "$out/declaration-client"
cd "$out"
./declaration > declaration-rust.txt
cmp "$g/oracle/base/declaration.txt" declaration-rust.txt
./declaration-client > declaration-k.txt
cmp declaration-rust.txt declaration-k.txt
for fault in skip replace; do
    GC_DECL_CONTROL="$fault" ./declaration-client > "declaration-$fault.txt"
    if cmp -s declaration-rust.txt "declaration-$fault.txt"; then
        echo "accepted declaration $fault" >&2
        exit 1
    fi
    echo "refused declaration $fault"
done
