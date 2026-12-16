set -euo pipefail
cd "$RUST_TREE"
export CARGO_TARGET_DIR="$d/stock-target"
mkdir -p "$d/stock/color/tests"
cp "$NUM_DIR/oracle/color_edges.rs" "$d/stock/color/tests/"
cp color/Cargo.toml "$d/stock/color/"
ln -sfn "$PWD/color/src" "$d/stock/color/src"
# Keep the original workspace package metadata and release settings.
mkdir -p "$d/stock/num/tests"
cp "$NUM_DIR/oracle/custom.rs" "$NUM_DIR/oracle/debug_flags.rs" "$d/stock/num/tests/"
cp num/Cargo.toml "$d/stock/num/"
ln -sfn "$PWD/num/src" "$d/stock/num/src"
{
  printf '[workspace]\nmembers=["num","color"]\nresolver="2"\n'
  sed -n '/^\[workspace.package\]/,/^$/p; /^\[profile.release\]/,/^$/p' Cargo.toml
} > "$d/stock/Cargo.toml"
cargo generate-lockfile --offline --manifest-path "$d/stock/Cargo.toml"
for job in test build; do
  cargo "$job" -j 1 --offline --locked --release --manifest-path "$d/stock/Cargo.toml" -p exact-num
done
cargo build -j 1 --offline --locked --release --manifest-path "$d/stock/Cargo.toml" -p exact-num --target wasm32-unknown-unknown
cargo test --offline --locked --release --manifest-path "$d/stock/Cargo.toml" -j 1 -p exact-color --test color_edges
