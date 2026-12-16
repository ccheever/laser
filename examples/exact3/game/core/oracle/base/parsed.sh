#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/parsed_fixture.py")
cp "$g/oracle/base/parsed.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/parsed.rs" -o "$out/parsed"
PARSED_ABI="$out/shared/parsed-abi/parsed_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/parsed_client.rs" -Lnative="$out/shared" -lstatic=parsed -o "$out/parsed-client"
cd "$out"
./parsed > parsed-rust.txt 2> parsed-input.txt
cmp "$g/oracle/base/parsed-input.txt" parsed-input.txt
cmp "$g/oracle/base/parsed.txt" parsed-rust.txt
./parsed-client > parsed-k.txt
cmp parsed-rust.txt parsed-k.txt
for fault in skip replace; do
    GC_PARSED_CONTROL="$fault" ./parsed-client > "parsed-$fault.txt"
    if cmp -s parsed-rust.txt "parsed-$fault.txt"; then
        echo "accepted parsed $fault" >&2
        exit 1
    fi
    echo "refused parsed $fault"
done
