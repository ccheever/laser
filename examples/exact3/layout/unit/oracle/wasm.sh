source /Users/ccheever/k-port/lanes/layout-unit/lane-env.sh
set -eu
export TMPDIR="$LANE_ROOT/scratch" OUT_DIR="$LANE_ROOT/scratch/u"
export LASER_WASM_CC=/opt/homebrew/opt/llvm@22/bin/clang
d="$OUT_DIR"
python3 oracle/wasm.py
cat wasm_runtime.lsrk >>"$d/wasm.lsrk"
exports=()
while read -r name; do exports+=(--wasm-export "laser_$name"); done < <(awk '/^@export_abi/{getline;split($2,a,"[(]");print a[1]}' "$d/wasm.lsrk")
"$LASER" build "$d/wasm.lsrk" --release --target=wasm32 --wasm-shim oracle/wasm_abi.c --lean "${exports[@]}" --wasm-ld-arg --export=__heap_base --wasm-ld-arg -zstack-size=524288 -o "$d/unit.wasm"
node oracle/wasm.js "$d/unit.wasm"
