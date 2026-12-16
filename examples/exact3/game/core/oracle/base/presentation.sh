#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/presentation_fixture.py")
cp "$g/oracle/base/presentation.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/presentation.rs" -o "$out/presentation"
PRESENTATION_ABI="$out/shared/presentation-abi/presentation_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/presentation_client.rs" -Lnative="$out/shared" -lstatic=presentation -o "$out/presentation-client"
cd "$out"
./presentation > presentation-rust.txt
cmp "$g/oracle/base/presentation.txt" presentation-rust.txt
./presentation-client > presentation-k.txt
cmp presentation-rust.txt presentation-k.txt
for fault in skip replace; do
    GC_PRESENTATION_CONTROL="$fault" ./presentation-client > "presentation-$fault.txt"
    if cmp -s presentation-rust.txt "presentation-$fault.txt"; then
        echo "accepted presentation $fault" >&2
        exit 1
    fi
    echo "refused presentation $fault"
done
