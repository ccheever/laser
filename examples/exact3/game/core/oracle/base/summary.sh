#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/summary_fixture.py")
cp "$g/oracle/base/summary.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/summary.rs" -o "$out/summary"
SUMMARY_ABI="$out/shared/summary-abi/summary_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/summary_client.rs" -Lnative="$out/shared" -lstatic=summary -o "$out/summary-client"
cd "$out"
./summary > summary-rust.txt 2> summary-input.txt
cmp "$g/oracle/base/summary-input.txt" summary-input.txt
cmp "$g/oracle/base/summary.txt" summary-rust.txt
./summary-client > summary-k.txt
cmp summary-rust.txt summary-k.txt
for fault in skip replace; do
    GC_SUMMARY_CONTROL="$fault" ./summary-client > "summary-$fault.txt"
    if cmp -s summary-rust.txt "summary-$fault.txt"; then
        echo "accepted summary $fault" >&2
        exit 1
    fi
    echo "refused summary $fault"
done
