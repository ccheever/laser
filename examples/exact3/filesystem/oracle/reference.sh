set -eu
source /home/ccheever/k-port/lanes/filesystem/lane-env.sh
export TMPDIR="$LANE_ROOT/scratch"
cd "$LANE_ROOT/rust"
cargo test --target-dir "$CARGO_TARGET_DIR/reference" --release --offline --locked -p exact-filesystem -- --test-threads=2
cargo build --target-dir "$CARGO_TARGET_DIR/reference" --release --offline --locked -p exact-filesystem
cp "$CARGO_TARGET_DIR/reference/release/exact-filesystem" "$TMPDIR/rust-filesystem"
