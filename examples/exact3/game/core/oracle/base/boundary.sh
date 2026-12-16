#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/boundary_fixture.py")
cp "$g/oracle/base/boundary.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/boundary.rs" -o "$out/boundary"
BOUNDARY_ABI="$out/shared/boundary-abi/boundary_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/boundary_client.rs" -Lnative="$out/shared" -lstatic=boundary -o "$out/boundary-client"
cd "$out"
./boundary > boundary-rust.txt
cmp "$g/oracle/base/boundary.txt" boundary-rust.txt
./boundary-client > boundary-k.txt
cmp boundary-rust.txt boundary-k.txt
for fault in skip replace; do
    GC_BOUNDARY_CONTROL="$fault" ./boundary-client > "boundary-$fault.txt"
    if cmp -s boundary-rust.txt "boundary-$fault.txt"; then
        echo "accepted boundary $fault" >&2
        exit 1
    fi
    echo "refused boundary $fault"
done
