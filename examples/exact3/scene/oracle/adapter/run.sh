#!/bin/bash
set -eu
src="$SCENE_DIR/oracle/adapter"
cd "$TMPDIR"
mkdir -p integration
cp -a --reflink=auto "$RUST_TREE/." integration/
python3 "$src/overlay.py"
cd integration
rustc --edition 2021 --crate-type rlib --crate-name scene_k -C opt-level=3 "$TMPDIR/abi/scene.rs" \
    -o "$TMPDIR/libscene_k.rlib" -L "native=$TMPDIR" -l static=scene
export RUSTC_WORKSPACE_WRAPPER="$src/rustc.sh"
export RUST_TEST_THREADS=1
status=0
RUSTFLAGS="--cfg exact_native --cfg exact_typography" cargo test --locked --offline -p exact-scene --lib presented_stack:: || status=$?
RUSTFLAGS="--cfg exact_native --cfg exact_typography" cargo test --locked --offline -p exact-scene --test unbound_tabs || status=$?
cargo test --locked --offline --no-fail-fast -p exact-scene -p exact-scene-images -p exact-painted --lib --tests || status=$?
exit "$status"
