#!/bin/bash
set -euo pipefail
out=${1:?joined workspace}
g="$GC_ROOT"
mapfile -t libs < "$out/libs"
cd "$RUST_TREE/game"
sed -n '1,/^#\[test\]/ { /^#\[test\]/!p; }; /^fn run_advance(/,/^}$/p' core/tests/rig/rig.rs > "$out/scene.rs"
cp "$g/oracle/base/camera.rs" "$out/"
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    "${libs[@]}" "$out/camera.rs" -o "$out/camera"
CAMERA_ABI="$out/shared/camera-abi/camera_test.rs" \
    rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 \
    "$g/oracle/base/camera_client.rs" -Lnative="$out/shared" -lstatic=camera -o "$out/camera-client"
cd "$out"
./camera > camera-rust.txt
cmp "$g/oracle/base/camera.txt" camera-rust.txt
./camera-client > camera-k.txt
cmp camera-rust.txt camera-k.txt
for fault in skip replace; do
    GC_CAMERA_CONTROL="$fault" ./camera-client > "camera-$fault.txt"
    if cmp -s camera-rust.txt "camera-$fault.txt"; then
        echo "accepted camera $fault" >&2
        exit 1
    fi
    echo "refused camera $fault"
done
