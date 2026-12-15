#!/bin/bash
# Feature selection alone does not load the Apple tier-two module.
set -euo pipefail
export CT_ABI="$d" CARGO_NET_OFFLINE=true
export RUSTFLAGS="${RUSTFLAGS:-} --cfg exact_core_product --cfg exact_core_dynamic --cfg exact_tier2_text"
export CT_TRACE="$d/$1.tsv"
: > "$CT_TRACE"
case "$1" in
    dynamic*) cd "$d/tree" ;;
    reference*) cd "$RUST_TREE" ;;
    *) exit 2 ;;
esac
case "$1" in
    *-boot) set -- --test core_product ;;
    *) set -- --lib --test window_abi_1212 ;;
esac
cargo test --offline --locked --no-fail-fast --target-dir "$CARGO_TARGET_DIR/coretext-k/dynamic-target" -p exact-apple-session --features tier2-text "$@"
