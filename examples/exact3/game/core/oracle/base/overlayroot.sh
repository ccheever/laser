#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/overlayroot_fixture.py")
cp "$g/oracle/base/overlayroot.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/overlayroot.rs" -o "$out/overlayroot"
OVERLAYROOT_ABI="$out/shared/overlayroot-abi/overlayroot_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/overlayroot_client.rs" -Lnative="$out/shared" -lstatic=overlayroot -o "$out/overlayroot-client"
cd "$out"
./overlayroot > overlayroot-rust.txt 2> overlayroot-input.txt
cmp "$g/oracle/base/overlayroot-input.txt" overlayroot-input.txt
cmp "$g/oracle/base/overlayroot.txt" overlayroot-rust.txt
./overlayroot-client > overlayroot-k.txt
cmp overlayroot-rust.txt overlayroot-k.txt
for fault in skip replace; do
    GC_OVERLAYROOT_CONTROL="$fault" ./overlayroot-client > "overlayroot-$fault.txt"
    if cmp -s overlayroot-rust.txt "overlayroot-$fault.txt"; then
        echo "accepted overlayroot $fault" >&2
        exit 1
    fi
    echo "refused overlayroot $fault"
done
