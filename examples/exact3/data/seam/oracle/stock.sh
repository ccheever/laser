#!/bin/bash
source /Users/ccheever/k-port/lanes/data-seam/lane-env.sh
set -eu
export TMPDIR="$LANE_ROOT/scratch"
mkdir -p "$TMPDIR/stock"
cd "$TMPDIR/stock"
{
 echo '[workspace]'
 echo 'resolver="2"'
 echo 'members=["logic/abi","data/seam","apps/caltrain/data","plan/analysis","canvas","grants","js/value","num","motion","color","plan"]'
 sed -n '/^\[workspace.package\]/,/^$/p; /^\[profile.release\]/,/^$/p' "$LANE_ROOT/rust/Cargo.toml"
} >Cargo.toml
for p in logic/abi data/seam apps/caltrain/data plan canvas grants js/value num motion color; do
 mkdir -p "$(dirname "$p")"
 ln -sfn "$LANE_ROOT/rust/$p" "$p"
done
cp "$LANE_ROOT/rust/Cargo.lock" .
cargo metadata --offline --format-version=1 > "$TMPDIR/metadata.json"
cargo test --offline --locked -p exact-data-seam -p caltrain-data -p exact-plan-analysis -p exact-logic-abi
