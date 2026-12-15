#!/usr/bin/env bash
source "$LANE_ROOT/lane-env.sh"
set -eu
export S=$LANE_ROOT/scratch R=$LANE_ROOT/rust/gpu TMPDIR=$LANE_ROOT/scratch
cd "$LANE_ROOT/laser/examples/exact3/gpu/manifest"
cargo build --offline --locked --manifest-path "$R/Cargo.toml" --release -p exact-gpu-manifest -p exact-gpu-device
cat device.lsrk bytes.lsrk hash.lsrk checksum.lsrk dxil.lsrk tests.lsrk > "$S/gm.lsrk"
"$LASER" test "$S/gm.lsrk"
"$LASER" build "$S/gm.lsrk" --lean --target=native64 --release --emit-abi "$S/abi" --static-lib "$S/libgm.a"
lib=$CARGO_TARGET_DIR/release
rustc -O --edition 2024 oracle/main.rs --extern exact_gpu_manifest="$lib/libexact_gpu_manifest.rlib" --extern exact_gpu_device="$lib/libexact_gpu_device.rlib" -L "$S" -lstatic=gm -o "$S/check"
"$S/check"
