#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/actions_fixture.py")
cp "$g/oracle/base/actions.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/actions.rs" -o "$out/actions"
ACTIONS_ABI="$out/shared/actions-abi/actions_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/actions_client.rs" -Lnative="$out/shared" -lstatic=actions -o "$out/actions-client"
cd "$out"
./actions > actions-rust.txt 2> actions-input.txt
cmp "$g/oracle/base/actions-input.txt" actions-input.txt
cmp "$g/oracle/base/actions.txt" actions-rust.txt
./actions-client > actions-k.txt
cmp actions-rust.txt actions-k.txt
for fault in skip replace; do
    GC_ACTIONS_CONTROL="$fault" ./actions-client > "actions-$fault.txt"
    if cmp -s actions-rust.txt "actions-$fault.txt"; then
        echo "accepted actions $fault" >&2
        exit 1
    fi
    echo "refused actions $fault"
done
