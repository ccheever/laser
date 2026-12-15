#!/usr/bin/env bash
source "$LANE_ROOT/lane-env.sh"
set -eu
lib="$CARGO_TARGET_DIR/release"
cargo build --manifest-path "$R/Cargo.toml" --offline --locked --release -p exact-gpu-device -p exact-gpu-manifest
python3 oracle/adapter/overlay.py record
rustc -L dependency="$lib/deps" --edition 2024 -O oracle/reference.rs --extern exact_gpu_manifest="$lib/libexact_gpu_manifest.rlib" --extern exact_gpu_device="$lib/libexact_gpu_device.rlib" -o "$S/reference"
: > "$S/vectors"
cargo test --target-dir "$S/capture-build" --offline --locked --release --manifest-path "$S/capture/Cargo.toml" -p exact-gpu-manifest -- --include-ignored --test-threads=1
"$S/reference"
sed -n '/^fn compress(/,/^}/p' "$R/manifest/src/hash.rs" > "$S/compress.rs"
rustc -O --edition 2024 -L dependency="$lib/deps" oracle/checkpoints.rs --extern exact_gpu_manifest="$lib/libexact_gpu_manifest.rlib" -o "$S/checkpoints-bin"
"$S/checkpoints-bin"
