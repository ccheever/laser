set -eu
export TMPDIR="$CARGO_TARGET_DIR/scene-check"
mkdir -p "$TMPDIR/stock"
cp -a "$RUST_TREE/." "$TMPDIR/stock/"
export CARGO_TARGET_DIR="$TMPDIR/stock-target" RUST_TEST_THREADS=1
cd "$TMPDIR/stock"
status=0
RUSTFLAGS="--cfg exact_native --cfg exact_typography" cargo test --locked --offline -p exact-scene --lib presented_stack:: || status=$?
RUSTFLAGS="--cfg exact_native --cfg exact_typography" cargo test --locked --offline -p exact-scene --test unbound_tabs || status=$?
cargo test --locked --offline --no-fail-fast -p exact-scene -p exact-scene-images -p exact-painted --lib --tests || status=$?
exit "$status"
