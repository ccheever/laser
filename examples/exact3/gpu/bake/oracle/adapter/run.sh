#!/usr/bin/env bash
set -euo pipefail
run_cases() {
    local root=$1 prefix=$2 crate
    for crate in exact-gpu-bake exact-gpu-painter; do
        cargo test --manifest-path "$root/Cargo.toml" --offline --locked -p "$crate" --features exact-gpu-bake/vulkan -- --test-threads=1 2>&1 | tee "$S/$prefix$crate.log"
    done
    cargo test --manifest-path "$root/Cargo.toml" --offline --locked -p exact-gpu-painter --features exact-gpu-bake/vulkan --lib -- --ignored --test-threads=1 2>&1 | tee "$S/${prefix}painter-sweeps.log"
    if [[ $(uname -s) == Darwin ]]; then
        cargo test --manifest-path "$root/Cargo.toml" --offline --locked -p exact-gpu-bake --features vulkan --lib -- compiler::tests --include-ignored --test-threads=1 2>&1 | tee "$S/${prefix}compiler.log"
    fi
}
run_cases "$RUST_TREE/gpu" stock-
python3 oracle/adapter/overlay.py
python3 oracle/adapter/bypass.py
run_cases "$S/overlay" ""
