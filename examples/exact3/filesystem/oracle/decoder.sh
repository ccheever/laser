set -eu
dest="$TMPDIR/overlay/filesystem/examples"
mkdir -p "$dest"
cp oracle/decoder.rs "$dest/decoder.rs"
cd "$TMPDIR/overlay"
cargo rustc --offline --locked --release -p exact-filesystem --example decoder -- -L "native=$TMPDIR"
"$CARGO_TARGET_DIR/release/examples/decoder"
