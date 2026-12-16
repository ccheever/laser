#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/stagebatch_fixture.py")
cp "$g/oracle/base/stagebatch.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/stagebatch.rs" -o "$out/stagebatch"
STAGEBATCH_ABI="$out/shared/stagebatch-abi/stagebatch_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/stagebatch_client.rs" -Lnative="$out/shared" -lstatic=stagebatch -o "$out/stagebatch-client"
cd "$out"
./stagebatch > stagebatch-rust.txt 2> stagebatch-input.txt
cmp "$g/oracle/base/stagebatch-input.txt" stagebatch-input.txt
cmp "$g/oracle/base/stagebatch.txt" stagebatch-rust.txt
./stagebatch-client > stagebatch-k.txt
cmp stagebatch-rust.txt stagebatch-k.txt
for fault in skip replace; do
    GC_STAGEBATCH_CONTROL="$fault" ./stagebatch-client > "stagebatch-$fault.txt"
    if cmp -s stagebatch-rust.txt "stagebatch-$fault.txt"; then
        echo "accepted stagebatch $fault" >&2
        exit 1
    fi
    echo "refused stagebatch $fault"
done
