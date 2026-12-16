#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/resourcewire_fixture.py")
cp "$g/oracle/base/resourcewire.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/resourcewire.rs" -o "$out/resourcewire"
RESOURCEWIRE_ABI="$out/shared/resourcewire-abi/resourcewire_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/resourcewire_client.rs" -Lnative="$out/shared" -lstatic=resourcewire -o "$out/resourcewire-client"
cd "$out"
./resourcewire > resourcewire-rust.txt 2> resourcewire-input.txt
cmp "$g/oracle/base/resourcewire-input.txt" resourcewire-input.txt
cmp "$g/oracle/base/resourcewire.txt" resourcewire-rust.txt
./resourcewire-client > resourcewire-k.txt
cmp resourcewire-rust.txt resourcewire-k.txt
for fault in skip replace; do
    GC_RESOURCEWIRE_CONTROL="$fault" ./resourcewire-client > "resourcewire-$fault.txt"
    if cmp -s resourcewire-rust.txt "resourcewire-$fault.txt"; then
        echo "accepted resourcewire $fault" >&2
        exit 1
    fi
    echo "refused resourcewire $fault"
done
