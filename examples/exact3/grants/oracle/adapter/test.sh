set -eu
python3 oracle/adapter/stage.py
cd "$RUST_TREE"
export RUSTFLAGS="-C link-arg=$GR_WORK/grants.o"
cargo test --offline --locked --release --manifest-path "$GR_WORK/integration/Cargo.toml" --workspace
cargo run --offline --locked --release --manifest-path "$GR_WORK/integration/grants/Cargo.toml" --example typed
