source "$LANE_ROOT/lane-env.sh"
set -eu
export S="$LANE_ROOT/scratch" TMPDIR="$LANE_ROOT/scratch"
cd "$LANE_ROOT/laser/examples/exact3/store/collection-api"
deps=()
for d in "$CARGO_TARGET_DIR"/release/build/*/*/out; do deps+=(-L "dependency=$d"); done
api=("$CARGO_TARGET_DIR"/release/build/exact-collection-api/*/out/libexact_collection_api*.rlib)
python3 oracle/fixtures.py
store=("$CARGO_TARGET_DIR"/release/build/exact-store-api/*/out/libexact_store_api*.rlib)
extras=()
for crate in exact-collection exact-store-memory sha2; do
    libs=("$CARGO_TARGET_DIR"/release/build/"$crate"/*/out/lib*.rlib)
    for lib in "${libs[0]}" "${libs[0]%.rlib}.rmeta"; do extras+=(--extern "${crate//-/_}=$lib"); done
done
rustc "${extras[@]}" -O --edition 2021 oracle/harvest.rs --extern exact_store_api="${store[0]}" --extern exact_store_api="${store[0]%.rlib}.rmeta" --extern exact_collection_api="${api[0]}" --extern exact_collection_api="${api[0]%.rlib}.rmeta" "${deps[@]}" -o "$S/harvest"
"$S/harvest"
