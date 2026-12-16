#!/usr/bin/env bash
# Build and exercise the exported K forms from a separate consumer.
set -euo pipefail
cd "$(dirname "$0")/.."
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${K_PIN:?}" "${RUST_TREE:?}" "${CARGO_TARGET_DIR:?}" "${EXACT3_PIN:?}"
export VK_DIR="$CARGO_TARGET_DIR/gpu-manifest-shared"
export PYTHONDONTWRITEBYTECODE=1 TMPDIR="$VK_DIR"
mkdir -p "$VK_DIR/bin"
# Standalone runs can use rust-lld's Wasm driver on Linux too.
version=$(clang -dumpversion | cut -d. -f1)
if [[ $(uname -s) == Linux ]] && ! command -v "wasm-ld-$version" >/dev/null; then
    host=$(rustc -vV | sed -n 's/host: //p')
    ln -sfn "$(rustc --print sysroot)/lib/rustlib/$host/bin/gcc-ld/wasm-ld" "$VK_DIR/bin/wasm-ld-$version"
fi
export PATH="$VK_DIR/bin:$PATH"
bash shared/prepare.sh
cargo build --manifest-path "$RUST_TREE/gpu/Cargo.toml" --offline --locked --release \
    -p exact-gpu-device -p exact-gpu-manifest --message-format=json > "$VK_DIR/gpu.jsonl"
python3 oracle/link.py "$VK_DIR/gpu.jsonl" exact_gpu_manifest,exact_gpu_device -O shared/fixture.rs -o "$VK_DIR/fixture"
"$VK_DIR/fixture" > "$VK_DIR/cases.lsrk"
cat shared/imports.txt "$VK_DIR/cases.lsrk" > "$VK_DIR/consumer.lsrk"
python3 oracle/laser_test.py "$VK_DIR/consumer.lsrk" --pilot-fuel 20000000
bash shared/build_tests.sh
python3 shared/evidence.py
