source "$LANE_ROOT/lane-env.sh"
set -eu
cd "$LANE_ROOT/scratch"
mkdir -p reference
cd reference
for d in api collection-api memory collection; do
  mkdir -p "$d"
  p="$LANE_ROOT/rust/store/$d"
  ln -sfn "$p/src" "$d/src"
  cp "$p/Cargo.toml" "$d/"
done
ln -sfn "$LANE_ROOT/rust/store/collection-api/tests" collection-api/tests
sed -i '/^\[dev-dependencies\]/,$d' collection/Cargo.toml
cat > Cargo.toml <<'TOML'
[workspace]
members = ["api", "collection-api", "memory", "collection"]
resolver = "2"
[workspace.package]
edition = "2021"
version = "0.1.0"
license = "MIT"
TOML
cp "$LANE_ROOT/rust/Cargo.lock" .
cargo metadata --offline --format-version 1 > ../metadata.json
cargo test --release -p exact-collection-api --offline --locked > ../stock.log 2>&1
