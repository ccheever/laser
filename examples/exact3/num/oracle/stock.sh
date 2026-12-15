source /Users/ccheever/k-port/lanes/num/lane-env.sh
set -euo pipefail
d=$LANE_ROOT/scratch
export TMPDIR="$d"
cd "$LANE_ROOT/rust"
# Keep the original workspace package metadata and release settings.
mkdir -p "$d/stock/num"
cp num/Cargo.toml "$d/stock/num/"
ln -sfn "$PWD/num/src" "$d/stock/num/src"
{
  printf '[workspace]\nmembers=["num"]\nresolver="2"\n'
  sed -n '/^\[workspace.package\]/,/^$/p; /^\[profile.release\]/,/^$/p' Cargo.toml
} > "$d/stock/Cargo.toml"
cargo generate-lockfile --offline --manifest-path "$d/stock/Cargo.toml"
for job in test build; do
  cargo "$job" --offline --locked --release --manifest-path "$d/stock/Cargo.toml" -p exact-num
done
cargo build --offline --locked --release --manifest-path "$d/stock/Cargo.toml" -p exact-num --target wasm32-unknown-unknown
