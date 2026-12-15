#!/bin/bash
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -eu
mkdir -p "$TMPDIR/stock"
cd "$TMPDIR/stock"
{
 echo '[workspace]'
 echo 'resolver="2"'
 echo 'members=["logic/abi","data/seam","apps/caltrain/data","plan/analysis","canvas","grants","js/value","num","motion","color","plan"]'
 sed -n '/^\[workspace.package\]/,/^$/p; /^\[profile.release\]/,/^$/p' "$RUST_TREE/Cargo.toml"
} >Cargo.toml
for p in logic/abi data/seam apps/caltrain/data plan canvas grants js/value num motion color; do
 mkdir -p "$(dirname "$p")"
 ln -sfn "$RUST_TREE/$p" "$p"
done
cp "$RUST_TREE/Cargo.lock" .
cargo metadata --offline --format-version=1 > "$TMPDIR/metadata.json"
cargo test --offline --locked -p exact-data-seam -p caltrain-data -p exact-plan-analysis -p exact-logic-abi
