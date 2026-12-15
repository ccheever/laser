set -eu
d="$OUT_DIR"
if [[ -z ${LASER_WASM_CC:-} ]]; then
    while read -r candidate; do
        if "$candidate" --print-targets | grep -q wasm32; then
            export LASER_WASM_CC="$candidate"
            break
        fi
    done < <(type -ap clang)
fi
: "${LASER_WASM_CC:?Set LASER_WASM_CC to clang with wasm32 support}"
python3 oracle/wasm.py
cat wasm_runtime.lsrk >>"$d/wasm.lsrk"
exports=()
while read -r name; do exports+=(--wasm-export "laser_$name"); done < <(awk '/^@export_abi/{getline;split($2,a,"[(]");print a[1]}' "$d/wasm.lsrk")
"$LASER" build "$d/wasm.lsrk" --release --target=wasm32 --wasm-shim oracle/wasm_abi.c --lean "${exports[@]}" --wasm-ld-arg --export=__heap_base --wasm-ld-arg -zstack-size=524288 -o "$d/unit.wasm"
node oracle/wasm.js "$d/unit.wasm"
