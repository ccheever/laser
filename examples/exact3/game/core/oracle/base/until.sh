#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/until_fixture.py")
cp "$g/oracle/base/until.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/until.rs" -o "$out/until"
UNTIL_ABI="$out/shared/until-abi/until_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/until_client.rs" -Lnative="$out/shared" -lstatic=until -o "$out/until-client"
cd "$out"
./until > until-rust.txt
cmp "$g/oracle/base/until.txt" until-rust.txt
./until-client > until-k.txt
cmp until-rust.txt until-k.txt
for fault in skip replace; do
    GC_UNTIL_CONTROL="$fault" ./until-client > "until-$fault.txt"
    if cmp -s until-rust.txt "until-$fault.txt"; then
        echo "accepted until $fault" >&2
        exit 1
    fi
    echo "refused until $fault"
done
