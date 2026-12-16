#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/capwire_fixture.py")
cp "$g/oracle/base/capwire.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/capwire.rs" -o "$out/capwire"
CAPWIRE_ABI="$out/shared/capwire-abi/capwire_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/capwire_client.rs" -Lnative="$out/shared" -lstatic=capwire -o "$out/capwire-client"
cd "$out"
./capwire > capwire-rust.txt
cmp "$g/oracle/base/capwire.txt" capwire-rust.txt
./capwire-client > capwire-k.txt
cmp capwire-rust.txt capwire-k.txt
for fault in skip replace; do
    GC_CAPWIRE_CONTROL="$fault" ./capwire-client > "capwire-$fault.txt"
    if cmp -s capwire-rust.txt "capwire-$fault.txt"; then
        echo "accepted capwire $fault" >&2
        exit 1
    fi
    echo "refused capwire $fault"
done
