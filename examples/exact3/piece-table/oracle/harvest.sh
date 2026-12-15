source /Users/ccheever/k-port/lanes/small-a/lane-env.sh
source oracle/env.sh
unset EXACT_BLESS
export VECTORS="$s/vectors" CARGO_MANIFEST_DIR="$LANE_ROOT/rust/$(basename "$PWD")"
: > "$VECTORS"
cp oracle/capture.rs oracle/paths.rs "$s"
python3 oracle/harvest.py "$s"
crate=exact_$(basename "$PWD" | tr - _)
lib="$CARGO_TARGET_DIR/release"
args=(-C codegen-units=1)
if [ "$crate" = exact_diag ]; then
    json=$(ls -t "$lib"/deps/libserde_json-*.rlib | head -1)
    args+=(--extern "serde_json=$json")
fi
rustc --edition 2021 -C opt-level=3 -C lto=thin -C codegen-units=1 -C panic=abort -L dependency="$lib/deps" --extern "$crate=$lib/lib$crate.rlib" "${args[@]}" "$s/harvest.rs" -o "$s/harvest"
"$s/harvest" > "$s/harvest.log"
wc -l "$VECTORS"
