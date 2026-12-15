set -eu
cd "$S"
mkdir -p reference
cd reference
for d in api collection-api memory collection; do
  mkdir -p "$d"
  p="$RUST_TREE/store/$d"
  ln -sfn "$p/src" "$d/src"
  cp "$p/Cargo.toml" "$d/"
done
ln -sfn "$RUST_TREE/store/collection-api/tests" collection-api/tests
sed '/^\[dev-dependencies\]/,$d' collection/Cargo.toml > collection/manifest
mv collection/manifest collection/Cargo.toml
cat > Cargo.toml <<'TOML'
[workspace]
members = ["api", "collection-api", "memory", "collection"]
resolver = "2"
[workspace.package]
edition = "2021"
version = "0.1.0"
license = "MIT"
TOML
cp "$RUST_TREE/Cargo.lock" .
cargo metadata --offline --format-version 1 > ../metadata.json
cargo test --release -p exact-collection-api --offline --locked --no-run --message-format=json > ../artifacts.jsonl
cargo test --release -p exact-collection-api --offline --locked > ../stock.log 2>&1
