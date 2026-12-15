#!/bin/bash
source "${LANE_ROOT:?}/lane-env.sh"
set -eu
export TMPDIR="$LANE_ROOT/scratch"
src="$LANE_ROOT/laser/examples/exact3/scene"
cd "$LANE_ROOT/rust"
cargo build --offline --locked --release -p exact-scene -p exact-scene-images --features exact-scene/native_headers
compiler=$(rustup which rustc)
cd "$TMPDIR"
cat "$src"/{revision,reorder_payload,pixel_grid,pixel_grid_tests,symbol,walk_stub,producer}.lsrk > scene.lsrk
"$LASER" test scene.lsrk --target=native64
for target in native64 wasm32; do
    "$LASER" verify scene.lsrk --lean --target="$target" > "$target.log" || { cat "$target.log"; exit 1; }
    grep "LEAN CHECKED" "$target.log"
done
"$LASER" build scene.lsrk --release --lean --target=native64 --emit-abi abi --static-lib "$TMPDIR/libscene.a" >native.log
deps=()
for dir in "$CARGO_TARGET_DIR"/release/{deps,build/*/*/out}; do deps+=(-L "dependency=$dir"); done
"$compiler" --edition 2021 -C panic=abort -C opt-level=3 "$src/oracle/main.rs" "${deps[@]}" --extern exact_scene="$CARGO_TARGET_DIR/release/libexact_scene.rlib" --extern exact_scene_images="$CARGO_TARGET_DIR/release/libexact_scene_images.rlib" -L . -l static=scene -o compare
./compare
"$LASER" build scene.lsrk --release --lean --target=wasm32 -o scene.wasm
node "$src/oracle/run.js"
python3 "$src/oracle/mutate.py"
