#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/lookdecode_fixture.py")
cp "$g/oracle/base/lookdecode.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/lookdecode.rs" -o "$out/lookdecode"
LOOKDECODE_ABI="$out/shared/lookdecode-abi/lookdecode_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/lookdecode_client.rs" -Lnative="$out/shared" -lstatic=lookdecode -o "$out/lookdecode-client"
cd "$out"
./lookdecode > lookdecode-rust.txt 2> lookdecode-input.txt
cmp "$g/oracle/base/lookdecode-input.txt" lookdecode-input.txt
cmp "$g/oracle/base/lookdecode.txt" lookdecode-rust.txt
./lookdecode-client > lookdecode-k.txt
cmp lookdecode-rust.txt lookdecode-k.txt
for fault in skip replace; do
    GC_LOOKDECODE_CONTROL="$fault" ./lookdecode-client > "lookdecode-$fault.txt"
    if cmp -s lookdecode-rust.txt "lookdecode-$fault.txt"; then
        echo "accepted lookdecode $fault" >&2
        exit 1
    fi
    echo "refused lookdecode $fault"
done
