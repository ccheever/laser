#!/bin/bash
source /home/ccheever/k-port/lanes/gpu-device/lane-env.sh
set -eu
cd "$LANE_ROOT/laser/examples/exact3/gpu/device"
export S="$LANE_ROOT/scratch" R="$LANE_ROOT/rust/gpu/device" TMPDIR="$LANE_ROOT/scratch" PATH="$HOME/.bun-1.4.5/bin:$PATH"
cat schema.lsrk types.lsrk lifecycle.lsrk pacing.lsrk shader.lsrk wire.lsrk javascript.lsrk tests/*.lsrk >"$S/device.lsrk"
"$LASER" test "$S/device.lsrk" --target=native64
"$LASER" build "$S/device.lsrk" --release --lean --target=native64 --emit-abi "$S/abi" --static-lib "$S/libgd.a"
cargo build --manifest-path "$R/Cargo.toml" --locked --offline --release --lib
for case in metrics life codec frames; do
rustc --edition=2021 -O oracle/$case.rs --extern exact_gpu_device="$CARGO_TARGET_DIR/release/libexact_gpu_device.rlib" -L "$S" -l static=gd -o "$S/$case"
"$S/$case"
done
"$LASER" build "$S/device.lsrk" --target=wasm32 --release --lean -o "$S/device.wasm"
node oracle/wasm.js
bun "$R/generate-reader.mjs" --check
if [[ "${QUICK:-0}" == 1 ]]; then exit 0; fi
python3 oracle/mutate.py
