set -eu
python3 oracle/adapter/stage.py
cd "$RUST_TREE"
export RUSTFLAGS="-C link-arg=$GR_WORK/grants.o"
cargo test --offline --locked --release --manifest-path "$GR_WORK/integration/Cargo.toml" --workspace
cargo run --offline --locked --release --manifest-path "$GR_WORK/integration/grants/Cargo.toml" --example typed
cargo run --offline --locked --release --manifest-path "$GR_WORK/integration/grants/Cargo.toml" --example public > "$GR_WORK/public.k"
unset RUSTFLAGS
cargo run --offline --locked --release --manifest-path "$GR_WORK/oracle/Cargo.toml" --example public > "$GR_WORK/public.rust"
cmp "$GR_WORK/public.rust" "$GR_WORK/public.k"
echo "$(wc -l < "$GR_WORK/public.k" | tr -d ' ') public policy results matched"
