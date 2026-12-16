#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/roots_fixture.py")
cp "$g/oracle/base/roots.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/roots.rs" -o "$out/roots"
ROOTS_ABI="$out/shared/roots-abi/roots_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/roots_client.rs" -Lnative="$out/shared" -lstatic=roots -o "$out/roots-client"
cd "$out"
./roots > roots-rust.txt 2> roots-input.txt
cmp "$g/oracle/base/roots-input.txt" roots-input.txt
cmp "$g/oracle/base/roots.txt" roots-rust.txt
./roots-client > roots-k.txt
cmp roots-rust.txt roots-k.txt
for fault in skip replace; do
    GC_ROOTS_CONTROL="$fault" ./roots-client > "roots-$fault.txt"
    if cmp -s roots-rust.txt "roots-$fault.txt"; then
        echo "accepted roots $fault" >&2
        exit 1
    fi
    echo "refused roots $fault"
done
