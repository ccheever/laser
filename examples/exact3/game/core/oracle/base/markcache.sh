#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/markcache_fixture.py")
cp "$g/oracle/base/markcache.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/markcache.rs" -o "$out/markcache"
MARKCACHE_ABI="$out/shared/markcache-abi/markcache_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/markcache_client.rs" -Lnative="$out/shared" -lstatic=markcache -o "$out/markcache-client"
cd "$out"
./markcache > markcache-rust.txt 2> markcache-input.txt
cmp "$g/oracle/base/markcache-input.txt" markcache-input.txt
cmp "$g/oracle/base/markcache.txt" markcache-rust.txt
./markcache-client > markcache-k.txt
cmp markcache-rust.txt markcache-k.txt
for fault in skip replace; do
    GC_MARKCACHE_CONTROL="$fault" ./markcache-client > "markcache-$fault.txt"
    if cmp -s markcache-rust.txt "markcache-$fault.txt"; then
        echo "accepted markcache $fault" >&2
        exit 1
    fi
    echo "refused markcache $fault"
done
