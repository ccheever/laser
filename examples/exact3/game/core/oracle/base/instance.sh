#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
cp "$g/oracle/base/instance.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/instance.rs" -o "$out/instance"
INSTANCE_ABI="$out/shared/instance-abi/instance_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/instance_client.rs" -Lnative="$out/shared" -lstatic=instance -o "$out/instance-client"
cd "$out"
./instance > instance-rust.txt
cmp "$g/oracle/base/instance.txt" instance-rust.txt
./instance-client > instance-k.txt
cmp instance-rust.txt instance-k.txt
for fault in skip replace; do
    GC_INSTANCE_CONTROL="$fault" ./instance-client > "instance-$fault.txt"
    if cmp -s instance-rust.txt "instance-$fault.txt"; then
        echo "accepted instance $fault" >&2
        exit 1
    fi
    echo "refused instance $fault"
done
