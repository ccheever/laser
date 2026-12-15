#!/usr/bin/env bash
set -eu
cargo build --manifest-path "$R/Cargo.toml" --offline --locked --release -p exact-gpu-device -p exact-gpu-manifest --message-format=json > "$S/gpu.jsonl"
python3 oracle/adapter/overlay.py record
python3 oracle/link.py "$S/gpu.jsonl" exact_gpu_manifest,exact_gpu_device -O oracle/reference.rs -o "$S/reference"
: > "$S/vectors"
cargo test --target-dir "$S/capture-build" --offline --locked --release --manifest-path "$S/capture/Cargo.toml" -p exact-gpu-manifest -- --include-ignored --test-threads=1
"$S/reference"
sed -n '/^fn compress(/,/^}/p' "$R/manifest/src/hash.rs" > "$S/compress.rs"
python3 oracle/link.py "$S/gpu.jsonl" exact_gpu_manifest -O oracle/checkpoints.rs -o "$S/checkpoints-bin"
"$S/checkpoints-bin"
