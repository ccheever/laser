#!/bin/bash
set -euo pipefail
kind=$1
export CT_ABI="$d" CT_TRACE="$d/$kind.tsv" CARGO_NET_OFFLINE=true
: >"$CT_TRACE"
case "$kind" in
    selected) cd "$d/tree" ;;
    selected-stock) cd "$RUST_TREE" ;;
    *) exit 2 ;;
esac
# Get the compiler's exact dependency paths, including both the contract
# compiler and the generator of plan-specific links. Recompile the Apple
# library and tests with the product cfg for each plan in selected.py.
export RUSTFLAGS="${RUSTFLAGS:-} --cfg exact_core_product --cfg exact_core_dynamic --cfg exact_tier2_text"
cargo test --offline --locked --no-run --message-format=json --target-dir "$CARGO_TARGET_DIR/coretext-k/dynamic-target" -p exact-apple-session --features tier2-text --test window_abi_1212 >"$d/$kind.jsonl"
unset RUSTFLAGS
python3 "$src/oracle/selected.py" "$kind"
