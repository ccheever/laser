#!/usr/bin/env bash
set -eu
lib="$CARGO_TARGET_DIR/release"
rustc -O --edition 2024 oracle/scale.rs -L dependency="$lib/deps" --extern exact_gpu_manifest="$lib/libexact_gpu_manifest.rlib" --extern exact_gpu_device="$lib/libexact_gpu_device.rlib" -L "$S" -lstatic=gm -o "$S/scale"
"$S/scale"
