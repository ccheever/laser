#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/stepbind_fixture.py")
cp "$g/oracle/base/stepbind.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/stepbind.rs" -o "$out/stepbind"
STEPBIND_ABI="$out/shared/stepbind-abi/stepbind_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/stepbind_client.rs" -Lnative="$out/shared" -lstatic=stepbind -o "$out/stepbind-client"
cd "$out"
./stepbind > stepbind-rust.txt 2> stepbind-input.txt
cmp "$g/oracle/base/stepbind-input.txt" stepbind-input.txt
cmp "$g/oracle/base/stepbind.txt" stepbind-rust.txt
./stepbind-client > stepbind-k.txt
cmp stepbind-rust.txt stepbind-k.txt
for fault in skip replace; do
    GC_STEPBIND_CONTROL="$fault" ./stepbind-client > "stepbind-$fault.txt"
    if cmp -s stepbind-rust.txt "stepbind-$fault.txt"; then
        echo "accepted stepbind $fault" >&2
        exit 1
    fi
    echo "refused stepbind $fault"
done
