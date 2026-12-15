#!/bin/bash
source /home/ccheever/k-port/lanes/gpu-device/lane-env.sh
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1
cd "$LANE_ROOT/laser/examples/exact3/gpu/device"
export S="$LANE_ROOT/scratch" R="$LANE_ROOT/rust/gpu/device" TMPDIR="$LANE_ROOT/scratch" PATH="$HOME/.bun-1.4.5/bin:$PATH"
cargo test --offline --locked --manifest-path "$R/Cargo.toml" | tee "$S/stock.log"
python3 oracle/harvest.py >"$S/harvest.log"
cargo build --offline --locked --manifest-path "$R/Cargo.toml" --lib
rustc --edition 2021 -O oracle/vectors.rs --extern exact_gpu_device="$CARGO_TARGET_DIR/debug/libexact_gpu_device.rlib" -o "$S/vectors-bin"
"$S/vectors-bin"
cat schema.lsrk types.lsrk lifecycle.lsrk pacing.lsrk shader.lsrk wire.lsrk table.lsrk commands.lsrk bindings.lsrk compute.lsrk render.lsrk errors.lsrk validate.lsrk javascript.lsrk oracle/validate_replay.lsrk oracle/replay.lsrk tests/*.lsrk >"$S/device.lsrk"
"$LASER" test "$S/device.lsrk" --target=native64 | tee "$S/direct.log"
"$LASER" build "$S/device.lsrk" --release --lean --target=native64 --emit-abi "$S/abi" --static-lib "$S/libgd.a" | tee "$S/build.log"
cargo build --manifest-path "$R/Cargo.toml" --locked --offline --release --lib
for case in metrics life codec frames play; do
rustc --edition=2021 -O oracle/$case.rs --extern exact_gpu_device="$CARGO_TARGET_DIR/release/libexact_gpu_device.rlib" -L "$S" -l static=gd -o "$S/$case"
"$S/$case"
done
"$LASER" build "$S/device.lsrk" --target=wasm32 --release --lean -o "$S/device.wasm"
node oracle/wasm.js | tee "$S/wasm.log"
bun "$R/generate-reader.mjs" --check
if [[ "${QUICK:-0}" == 1 ]]; then exit 0; fi
python3 oracle/mutate.py | tee "$S/mutations.log"
python3 oracle/arms.py wire
python3 oracle/evidence.py
