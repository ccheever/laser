source "$LANE_ROOT/lane-env.sh"
set -eu
export S="$LANE_ROOT/scratch" TMPDIR="$LANE_ROOT/scratch"
cd "$LANE_ROOT/laser/examples/exact3/store/collection-api"
"$LASER" build "$S/collection.lsrk" --target=native64 --release --lean --emit-abi "$S/native" --static-lib "$S/native/libcollection.a"
for target in native64 wasm32; do
    "$LASER" verify "$S/collection.lsrk" --lean --target="$target" --json > "$S/$target.json"
done
"$LASER" build "$S/collection.lsrk" --target=wasm32 --release --lean -o "$S/run.wasm"
node oracle/wasm.js
deps=()
for d in "$CARGO_TARGET_DIR"/release/build/*/*/out; do deps+=(-L "dependency=$d"); done
api=("$CARGO_TARGET_DIR"/release/build/exact-collection-api/*/out/libexact_collection_api*.rlib)
python3 oracle/fixtures.py
rustc -O --edition 2021 oracle/main.rs --extern exact_collection_api="${api[0]}" --extern exact_collection_api="${api[0]%.rlib}.rmeta" "${deps[@]}" -L "$S/native" -l static=collection -o "$S/compare"
"$S/compare"
for target in native64 wasm32; do
    "$LASER" verify "$S/wide.lsrk" --lean --target="$target" --json > "$S/wide_$target.json"
done
"$LASER" build "$S/wide.lsrk" --target=wasm32 --release --lean -o "$S/wide.wasm"
node oracle/wasm.js wide.wasm
mkdir -p "$S/wide"
"$LASER" build "$S/wide.lsrk" --target=native64 --release --lean --emit-abi "$S/wide" --static-lib "$S/wide/libwide.a"
rustc -O --edition 2021 oracle/wide.rs -L "$S/wide" -l static=wide -o "$S/runwide"
"$S/runwide"
