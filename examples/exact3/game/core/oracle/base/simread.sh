#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
sed -n '/^use exact_game_core::math::Pose;/,/^}$/p' core/tests/present_reads.rs > "$out/simfield.rs"
cp "$g/oracle/base/simread.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/simread.rs" -o "$out/simread"
SIMREAD_ABI="$out/shared/simread-abi/simread_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/simread_client.rs" -Lnative="$out/shared" -lstatic=simread -o "$out/simread-client"
cd "$out"
./simread > simread-rust.txt
cmp "$g/oracle/base/simread.txt" simread-rust.txt
./simread-client > simread-k.txt
cmp simread-rust.txt simread-k.txt
for fault in skip replace; do
    GC_SIMREAD_CONTROL="$fault" ./simread-client > "simread-$fault.txt"
    if cmp -s simread-rust.txt "simread-$fault.txt"; then
        echo "accepted simread $fault" >&2
        exit 1
    fi
    echo "refused simread $fault"
done
