#!/usr/bin/env bash
set -euo pipefail
python3 oracle/adapter/overlay.py
python3 oracle/adapter/bypass.py
for crate in exact-gpu-bake exact-gpu-painter; do
    cargo test --manifest-path "$S/overlay/Cargo.toml" --offline --locked -p "$crate" --features exact-gpu-bake/vulkan -- --test-threads=1 2>&1 | tee "$S/$crate.log"
done

if [[ $(uname -s) == Darwin ]]; then
    cargo test --manifest-path "$S/overlay/Cargo.toml" --offline --locked -p exact-gpu-bake --features vulkan --lib -- compiler::tests --include-ignored --test-threads=1 2>&1 | tee "$S/compiler.log"
fi
