#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/recording_fixture.py")
cp "$g/oracle/base/recording.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc -C debug-assertions=yes --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/recording.rs" -o "$out/recording"
RECORDING_ABI="$out/shared/recording-abi/recording_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/recording_client.rs" -Lnative="$out/shared" -lstatic=recording -o "$out/recording-client"
cd "$out"
./recording > recording-rust.txt 2> recording-input.txt
cmp "$g/oracle/base/recording-input.txt" recording-input.txt
cmp "$g/oracle/base/recording.txt" recording-rust.txt
./recording-client > recording-k.txt
cmp recording-rust.txt recording-k.txt
for fault in skip replace; do
    GC_RECORDING_CONTROL="$fault" ./recording-client > "recording-$fault.txt"
    if cmp -s recording-rust.txt "recording-$fault.txt"; then
        echo "accepted recording $fault" >&2
        exit 1
    fi
    echo "refused recording $fault"
done
