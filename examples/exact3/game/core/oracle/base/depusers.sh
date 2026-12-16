#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/depusers_fixture.py")
cp "$g/oracle/base/depusers.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/depusers.rs" -o "$out/depusers"
DEPUSERS_ABI="$out/shared/depusers-abi/depusers_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/depusers_client.rs" -Lnative="$out/shared" -lstatic=depusers -o "$out/depusers-client"
cd "$out"
./depusers > depusers-rust.txt 2> depusers-input.txt
cmp "$g/oracle/base/depusers-input.txt" depusers-input.txt
cmp "$g/oracle/base/depusers.txt" depusers-rust.txt
./depusers-client > depusers-k.txt
cmp depusers-rust.txt depusers-k.txt
for fault in skip replace; do
    GC_DEPUSERS_CONTROL="$fault" ./depusers-client > "depusers-$fault.txt"
    if cmp -s depusers-rust.txt "depusers-$fault.txt"; then
        echo "accepted depusers $fault" >&2
        exit 1
    fi
    echo "refused depusers $fault"
done
