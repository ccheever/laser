#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/listing_fixture.py")
cp "$g/oracle/base/listing.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/listing.rs" -o "$out/listing"
LISTING_ABI="$out/shared/listing-abi/listing_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/listing_client.rs" -Lnative="$out/shared" -lstatic=listing -o "$out/listing-client"
cd "$out"
./listing > listing-rust.txt 2> listing-input.txt
cmp "$g/oracle/base/listing-input.txt" listing-input.txt
cmp "$g/oracle/base/listing.txt" listing-rust.txt
./listing-client > listing-k.txt
cmp listing-rust.txt listing-k.txt
for fault in skip replace; do
    GC_LISTING_CONTROL="$fault" ./listing-client > "listing-$fault.txt"
    if cmp -s listing-rust.txt "listing-$fault.txt"; then
        echo "accepted listing $fault" >&2
        exit 1
    fi
    echo "refused listing $fault"
done
