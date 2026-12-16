#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/describe_fixture.py")
cp "$g/oracle/base/describe.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/describe.rs" -o "$out/describe"
DESCRIBE_ABI="$out/shared/describe-abi/describe_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/describe_client.rs" -Lnative="$out/shared" -lstatic=describe -o "$out/describe-client"
cd "$out"
./describe > describe-rust.txt 2> describe-input.txt
cmp "$g/oracle/base/describe-input.txt" describe-input.txt
cmp "$g/oracle/base/describe.txt" describe-rust.txt
./describe-client > describe-k.txt
cmp describe-rust.txt describe-k.txt
for fault in skip replace; do
    GC_DESCRIBE_CONTROL="$fault" ./describe-client > "describe-$fault.txt"
    if cmp -s describe-rust.txt "describe-$fault.txt"; then
        echo "accepted describe $fault" >&2
        exit 1
    fi
    echo "refused describe $fault"
done
