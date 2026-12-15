source /Users/ccheever/k-port/lanes/small-a/lane-env.sh
source oracle/env.sh
export LC_ALL=C
cat *.lsrk > "$s/port.lsrk"
"$LASER" test "$s/port.lsrk" --target=native64 --json
"$LASER" build "$s/port.lsrk" --release --lean --target=native64 --emit-abi "$s/abi" --static-lib "$s/libport.a" --json > "$s/build.json"
export BINDINGS="$s/abi/port.rs"
crate=exact_$(basename "$PWD" | tr - _)
lib="$CARGO_TARGET_DIR/release"
json=$(ls -t "$lib"/deps/libserde_json-*.rlib | head -1)
rustc --edition 2021 -C opt-level=3 -C lto=thin -C codegen-units=1 -C panic=abort -L "$s" -l static=port -L dependency="$lib/deps" --extern "$crate=$lib/lib$crate.rlib" --extern "serde_json=$json" oracle/check.rs -o "$s/check"
"$s/check"
for target in native64 wasm32; do
    "$LASER" verify "$s/port.lsrk" --lean --target="$target" --json > "$s/$target.json"
done
"$LASER" build "$s/port.lsrk" --lean --release --target=wasm32 --wasm-ld-arg -z --wasm-ld-arg stack-size=2097152 -o "$s/port.wasm"
node oracle/wasm.js "$s/port.wasm"
