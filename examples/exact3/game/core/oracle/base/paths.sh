#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/paths_fixture.py")
cp "$g/oracle/base/paths.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/paths.rs" -o "$out/paths"
PATHS_ABI="$out/shared/paths-abi/paths_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/paths_client.rs" -Lnative="$out/shared" -lstatic=paths -o "$out/paths-client"
cd "$out"
./paths > paths-rust.txt 2> paths-input.txt
cmp "$g/oracle/base/paths-input.txt" paths-input.txt
cmp "$g/oracle/base/paths.txt" paths-rust.txt
./paths-client > paths-k.txt
cmp paths-rust.txt paths-k.txt
for fault in skip replace; do
    GC_PATHS_CONTROL="$fault" ./paths-client > "paths-$fault.txt"
    if cmp -s paths-rust.txt "paths-$fault.txt"; then
        echo "accepted paths $fault" >&2
        exit 1
    fi
    echo "refused paths $fault"
done
