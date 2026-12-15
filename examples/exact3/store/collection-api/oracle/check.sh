source "$LANE_ROOT/lane-env.sh"
set -eu
export S="$LANE_ROOT/scratch" TMPDIR="$LANE_ROOT/scratch"
cd "$LANE_ROOT/laser/examples/exact3/store/collection-api"
cat $(cat oracle/order) > "$S/collection.lsrk"
"$LASER" test "$S/collection.lsrk" --target=native64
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
