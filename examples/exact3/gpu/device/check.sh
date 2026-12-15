#!/bin/bash
source /home/ccheever/k-port/lanes/gpu-device/lane-env.sh
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1
cd "$LANE_ROOT/laser/examples/exact3/gpu/device"
export S="$LANE_ROOT/scratch" R="$LANE_ROOT/rust/gpu/device" TMPDIR="$LANE_ROOT/scratch" PATH="$HOME/.bun-1.4.5/bin:$PATH"
mkdir -p "$S"
cat "$KPORT/compiler-pin" >"$S/run-pin"
cat "$KPORT/exact3-pin" >"$S/exact-pin"
cat $(cat sources.order) >"$S/device.lsrk"
bash oracle/check-native.sh
cargo build --manifest-path "$R/Cargo.toml" --locked --offline --release --lib
compile_oracle() {
    rustc --edition=2021 -O "oracle/$1.rs" --extern exact_gpu_device="$CARGO_TARGET_DIR/release/libexact_gpu_device.rlib" -L "$S" -l static=gd -o "$S/$1"
}
if [[ "${1:-}" == bench ]]; then
    compile_oracle bench
    /usr/bin/time -f 'joint_peak_rss_kib=%M' "$S/bench" 2>&1 | tee "$S/bench.log"
    exit
fi
cargo test --offline --locked --manifest-path "$R/Cargo.toml" 2>&1 | tee "$S/stock.log"
python3 oracle/harvest.py >"$S/harvest.log"
cargo build --offline --locked --manifest-path "$R/Cargo.toml" --lib
rustc --edition 2021 -O oracle/vectors.rs --extern exact_gpu_device="$CARGO_TARGET_DIR/debug/libexact_gpu_device.rlib" -o "$S/vectors-bin"
"$S/vectors-bin" | tee "$S/vectors.log"
CARGO_MANIFEST_DIR="$S/file-trace/device" rustc --edition=2024 "$R/src/bin/frames.rs" --extern exact_gpu_device="$CARGO_TARGET_DIR/release/libexact_gpu_device.rlib" -o "$S/stock-frames"
for case in metrics life codec frames play compact record size file_failures; do
    compile_oracle "$case"
    "$S/$case" | tee "$S/$case.log"
done
cp "$S/size.log" "$S/loans"
bash oracle/forced.sh | tee "$S/forced-result"
"$LASER" test "$S/device.lsrk" --target=native64 | tee "$S/direct.log"
for case in browser session; do
    python3 "oracle/$case.py"
    "$LASER" test "$S/$case.lsrk" --target=native64 | tee "$S/$case.log"
done
"$LASER" build "$S/device.lsrk" --target=wasm32 --release --lean -o "$S/device.wasm" | tee "$S/wasmbuild"
node oracle/wasm.js | tee "$S/wasm.log"
python3 oracle/arms.py wire
python3 oracle/arms.py validation
pids=()
for i in 0 1 2; do
    PARTS=3 PART=$i python3 oracle/scenes.py &
    pids+=("$!")
done
for pid in "${pids[@]}"; do wait "$pid"; done
python3 oracle/arms.py large
python3 oracle/mutate.py | tee "$S/mutations.log"
bash oracle/adapter/run.sh 2>&1 | tee "$S/adapter.log"
bash oracle/adapter/native.sh
cmp "$S/run-pin" "$KPORT/compiler-pin"
python3 oracle/evidence.py
