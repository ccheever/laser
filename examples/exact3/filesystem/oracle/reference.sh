set -eu
cd "$RUST_TREE"
cargo test --target-dir "$CARGO_TARGET_DIR/reference" --release --offline --locked -p exact-filesystem -- --test-threads=2
cargo build --target-dir "$CARGO_TARGET_DIR/reference" --release --offline --locked -p exact-filesystem
cp "$CARGO_TARGET_DIR/reference/release/exact-filesystem" "$TMPDIR/rust-filesystem"
