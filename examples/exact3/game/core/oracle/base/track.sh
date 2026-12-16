#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
(cd "$out"; python3 "$g/oracle/base/track_fixture.py")
cp "$g/oracle/base/track.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/track.rs" -o "$out/track"
TRACK_ABI="$out/shared/track-abi/track_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/track_client.rs" -Lnative="$out/shared" -lstatic=track -o "$out/track-client"
cd "$out"
./track > track-rust.txt 2> track-input.txt
cmp "$g/oracle/base/track-input.txt" track-input.txt
cmp "$g/oracle/base/track.txt" track-rust.txt
./track-client > track-k.txt
cmp track-rust.txt track-k.txt
for fault in skip replace; do
    GC_TRACK_CONTROL="$fault" ./track-client > "track-$fault.txt"
    if cmp -s track-rust.txt "track-$fault.txt"; then
        echo "accepted track $fault" >&2
        exit 1
    fi
    echo "refused track $fault"
done
