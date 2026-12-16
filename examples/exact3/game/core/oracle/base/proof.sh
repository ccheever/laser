#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/proof_fixture.py")
cp "$g/oracle/base/proof.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_store="$(cat "$out/proof-store")" \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/proof.rs" -o "$out/proof"
PROOF_ABI="$out/shared/proof-abi/proof_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/proof_client.rs" -Lnative="$out/shared" -lstatic=proof -o "$out/proof-client"
cd "$out"
./proof > proof-rust.txt
cmp "$g/oracle/base/proof.txt" proof-rust.txt
./proof-client > proof-k.txt
cmp proof-rust.txt proof-k.txt
for fault in skip replace; do
    GC_PROOF_CONTROL="$fault" ./proof-client > "proof-$fault.txt"
    if cmp -s proof-rust.txt "proof-$fault.txt"; then
        echo "accepted proof $fault" >&2
        exit 1
    fi
    echo "refused proof $fault"
done
