source /Users/ccheever/k-port/lanes/small-a/lane-env.sh
source oracle/env.sh
export LC_ALL=C
"$LASER" build "$s/port.lsrk" --release --lean --target=native64 --emit-abi "$s/abi" --static-lib "$s/libport.a" --json > "$s/build.json"
export BINDINGS="$s/abi/port.rs"
crate=exact_$(basename "$PWD" | tr - _)
lib="$CARGO_TARGET_DIR/release"
json=$(ls -t "$lib"/deps/libserde_json-*.rlib | head -1)
rustc --edition 2021 -C opt-level=3 -C lto=thin -C codegen-units=1 -C panic=abort -L "$s" -l static=port -L dependency="$lib/deps" --extern "$crate=$lib/lib$crate.rlib" --extern "serde_json=$json" oracle/check.rs -o "$s/check"
if [ "${1:-}" = bench ]; then
    /usr/bin/time -l "$s/check" bench
else
    "$s/check"
fi
