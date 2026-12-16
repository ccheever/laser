#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/capability_fixture.py")
cp "$g/oracle/base/capability.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/capability.rs" -o "$out/capability"
CAPABILITY_ABI="$out/shared/capability-abi/capability_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/capability_client.rs" -Lnative="$out/shared" -lstatic=capability -o "$out/capability-client"
cd "$out"
./capability > capability-rust.txt
cmp "$g/oracle/base/capability.txt" capability-rust.txt
./capability-client > capability-k.txt
cmp capability-rust.txt capability-k.txt
for fault in skip replace; do
    GC_CAPABILITY_CONTROL="$fault" ./capability-client > "capability-$fault.txt"
    if cmp -s capability-rust.txt "capability-$fault.txt"; then
        echo "accepted capability $fault" >&2
        exit 1
    fi
    echo "refused capability $fault"
done
