#!/usr/bin/env bash
set -euo pipefail
case_log() {
    local log=$1 rc=0
    shift
    cargo test --no-fail-fast "$@" >"$log" 2>&1 || rc=$?
    cat "$log"
    if ((rc)); then
        [[ $rc == 101 ]] && grep -q '^test result: FAILED' "$log" || return "$rc"
        if grep -q '^error: could not compile' "$log"; then return "$rc"; fi
    fi
}
run_cases() {
    local root=$1 prefix=$2 crate
    for crate in exact-gpu-bake exact-gpu-painter; do
        case_log "$S/$prefix$crate.log" --manifest-path "$root/Cargo.toml" --offline --locked -p "$crate" --features exact-gpu-bake/vulkan -- --test-threads=1
    done
    case_log "$S/${prefix}painter-sweeps.log" --manifest-path "$root/Cargo.toml" --offline --locked -p exact-gpu-painter --features exact-gpu-bake/vulkan --lib -- --ignored --test-threads=1
    if [[ $(uname -s) == Darwin ]]; then
        case_log "$S/${prefix}metal-hostile.log" --manifest-path "$root/Cargo.toml" --offline --locked -p exact-gpu-metal --test hostile -- --test-threads=1
        case_log "$S/${prefix}compiler.log" --manifest-path "$root/Cargo.toml" --offline --locked -p exact-gpu-bake --features vulkan --lib -- compiler::tests --include-ignored --test-threads=1
    fi
}
run_cases "$RUST_TREE/gpu" stock-
python3 oracle/adapter/overlay.py
python3 oracle/adapter/owners.py --hlsl
python3 oracle/adapter/owners.py
python3 oracle/adapter/bypass.py
run_cases "$S/overlay" ""
python3 oracle/adapter/reading.py
