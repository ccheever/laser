#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/sections_fixture.py")
cp "$g/oracle/base/sections.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/sections.rs" -o "$out/sections"
SECTIONS_ABI="$out/shared/sections-abi/sections_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/sections_client.rs" -Lnative="$out/shared" -lstatic=sections -o "$out/sections-client"
cd "$out"
./sections > sections-rust.txt 2> sections-input.txt
cmp "$g/oracle/base/sections-input.txt" sections-input.txt
cmp "$g/oracle/base/sections.txt" sections-rust.txt
./sections-client > sections-k.txt
cmp sections-rust.txt sections-k.txt
for fault in skip replace; do
    GC_SECTIONS_CONTROL="$fault" ./sections-client > "sections-$fault.txt"
    if cmp -s sections-rust.txt "sections-$fault.txt"; then
        echo "accepted sections $fault" >&2
        exit 1
    fi
    echo "refused sections $fault"
done
