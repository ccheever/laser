#!/bin/bash
set -eu
src="$SCENE_DIR"
cd "$RUST_TREE"
compiler=$(rustup which rustc)
if [ "$1" = measure ]; then
    export CARGO_TARGET_DIR="$TMPDIR/measure-oracle"
    export RUSTFLAGS="--cfg exact_core_no_std"
    cargo build --offline --locked --release -p exact-scene
elif [ "$1" = native ]; then
    export CARGO_TARGET_DIR="$TMPDIR/native-oracle"
    export RUSTFLAGS="--cfg exact_native --cfg exact_typography"
    cargo build --offline --locked --release -p exact-scene
else
    cargo build --offline --locked --release -p exact-scene -p exact-scene-images --features exact-scene/native_headers
fi
cd "$TMPDIR"
deps=()
for dir in "$CARGO_TARGET_DIR"/release/{deps,build/*/*/out}; do deps+=(-L "dependency=$dir"); done
flags=(--edition 2021 -C panic=abort -C opt-level=3 "${deps[@]}" --extern exact_scene="$CARGO_TARGET_DIR/release/libexact_scene.rlib")
if [ "$1" = measure ]; then
    "$compiler" "${flags[@]}" "$src/oracle/measure.rs" -o measure
    ./measure
elif [ "$1" = native ]; then
    "$compiler" "${flags[@]}" "$src/oracle/native.rs" -o native-vectors
    ./native-vectors
    "$compiler" "${flags[@]}" --cfg test "$src/oracle/positions.rs" -o positions
    ./positions
else
    flags+=(--extern exact_scene_images="$CARGO_TARGET_DIR/release/libexact_scene_images.rlib")
    if [ "$1" = vectors ]; then
        python3 "$src/oracle/fixtures.py" layout
        "$compiler" "${flags[@]}" "$src/oracle/harvest.rs" -o harvest
        ./harvest
        "$compiler" "${flags[@]}" "$src/oracle/placements.rs" -o placements
        ./placements
        "$compiler" "${flags[@]}" "$src/oracle/rich.rs" -o rich
        ./rich
        "$compiler" "${flags[@]}" --cfg test "$src/oracle/pairs.rs" -o pairs
        ./pairs
        "$compiler" "${flags[@]}" --cfg test --cfg scene_images "$src/oracle/pairs.rs" -o pairs-images
        ./pairs-images
        json=("$CARGO_TARGET_DIR"/release/build/serde_json/*/out/libserde_json-*.rlib)
        "$compiler" "${flags[@]}" --extern serde_json="${json[0]}" "$src/oracle/select.rs" -o select
        ./select
        "$compiler" "${flags[@]}" --extern serde_json="${json[0]}" "$src/oracle/emit.rs" -o emit-test
        (ulimit -c 0; ./emit-test)
        "$compiler" "${flags[@]}" --extern serde_json="${json[0]}" "$src/oracle/generators.rs" -o generators
        ./generators
        "$compiler" "${flags[@]}" --extern serde_json="${json[0]}" "$src/oracle/native_emit.rs" -o native-emit
        ./native-emit
    else
        "$compiler" "${flags[@]}" "$src/oracle/main.rs" -L . -l static=scene -o compare
        ./compare "$1"
    fi
fi
