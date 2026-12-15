#!/bin/bash
set -eu
src="$SCENE_DIR/oracle/adapter"
cd "$TMPDIR"
mkdir -p integration
cp -a "$RUST_TREE/." integration/
python3 "$src/overlay.py"
export SCENE_CALLS="$TMPDIR/scene-integration.calls"
python3 "$src/calls.py" instrument
# Separate Cargo's integration cache from the unmodified Rust recorders.
# Force build scripts to relink the current external K archive on warm runs.
export CARGO_TARGET_DIR="$TMPDIR/integration-target"
export SCENE_ADAPTER_RUN="$(python3 -c 'import uuid; print(uuid.uuid4())')"
for input in scene/build.rs scene/src/lib.rs scene/src/images.rs engine/core-plan/build.rs; do
    printf '\nconst _: &str = env!("SCENE_ADAPTER_RUN");\n' >> "integration/$input"
done
cd integration
rustc --edition 2021 --crate-type rlib --crate-name scene_k -C opt-level=3 "$TMPDIR/instrumented.rs" \
    -o "$TMPDIR/libscene_k.rlib" -L "native=$TMPDIR" -l static=scene
export RUSTC_WORKSPACE_WRAPPER="$src/rustc.sh"
export RUST_TEST_THREADS=1
status=0
RUSTFLAGS="--cfg exact_native --cfg exact_typography" cargo test --locked --offline -p exact-scene --lib presented_stack:: || status=$?
RUSTFLAGS="--cfg exact_native --cfg exact_typography" cargo test --locked --offline -p exact-scene --test unbound_tabs || status=$?
cargo test --locked --offline --no-fail-fast -p exact-scene -p exact-scene-images -p exact-painted --lib --tests || status=$?
cargo run --locked --offline -p exact-scene-images --example scene_forwarding
cd "$TMPDIR"
python3 "$src/calls.py" verify
exit "$status"
