#!/bin/bash
source "$LANE_ROOT/lane-env.sh"
set -eu
export TMPDIR="$LANE_ROOT/scratch"
src="$LANE_ROOT/laser/examples/exact3/scene/oracle/adapter"
cd "$TMPDIR"
mkdir -p integration
cp -a --reflink=auto "$LANE_ROOT/rust/." integration/
python3 "$src/overlay.py"
cd integration
rustc --edition 2021 --crate-type rlib --crate-name scene_k -C opt-level=3 "$TMPDIR/abi/scene.rs" \
    -o "$TMPDIR/libscene_k.rlib" -L "native=$TMPDIR" -l static=scene
export RUSTC_WORKSPACE_WRAPPER="$src/rustc.sh"
export RUST_TEST_THREADS=1
cargo test --locked --offline --no-fail-fast -p exact-scene -p exact-painted --lib --tests
