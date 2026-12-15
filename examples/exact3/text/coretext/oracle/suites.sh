#!/bin/bash
# Run all targets even when one of the pinned source audits fails.
set -euo pipefail
export CT_ABI="$d" CARGO_NET_OFFLINE=true
run_suite(){
    local name=$1
    shift
    local status=0
    "$@" >"$d/$name.log" 2>&1 || status=$?
    echo "$status" >"$d/$name.status"
    echo "$name exited $status"
    grep -E '^test .*\.\.\. FAILED|^error|^ *left: |^ *right: |^Swift has |contains process state' "$d/$name.log" || true
}
stock(){
    cd "$RUST_TREE"
    cargo test --offline --locked --no-fail-fast -p exact-text-coretext -p exact-apple-session --features exact-apple-session/tier2-text
}
measurements(){
    cd "$d/tree"
    export CT_TRACE="$d/measurements.tsv"
    : > "$CT_TRACE"
    cargo test --offline --locked --no-fail-fast --release -p exact-text-coretext --test audit_s0 --test cost --test spike -- --ignored --nocapture
}
run_suite integrated bash "$src/oracle/integrate.sh"
run_suite measurements measurements
run_suite products bash "$src/oracle/products.sh"
run_suite stock stock
