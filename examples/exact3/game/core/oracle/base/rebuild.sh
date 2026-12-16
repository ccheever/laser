#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/rebuild_fixture.py")
cp "$g/oracle/base/rebuild.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/rebuild.rs" -o "$out/rebuild"
REBUILD_ABI="$out/shared/rebuild-abi/rebuild_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/rebuild_client.rs" -Lnative="$out/shared" -lstatic=rebuild -o "$out/rebuild-client"
cd "$out"
./rebuild > rebuild-rust.txt
cmp "$g/oracle/base/rebuild.txt" rebuild-rust.txt
./rebuild-client > rebuild-k.txt
cmp rebuild-rust.txt rebuild-k.txt
for fault in skip replace; do
    GC_REBUILD_CONTROL="$fault" ./rebuild-client > "rebuild-$fault.txt"
    if cmp -s rebuild-rust.txt "rebuild-$fault.txt"; then
        echo "accepted rebuild $fault" >&2
        exit 1
    fi
    echo "refused rebuild $fault"
done
