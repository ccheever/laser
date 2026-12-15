#!/usr/bin/env bash
set -euo pipefail
export CORE_RUST="$RUST_TREE/engine/core"
src="$CORE"
export FIXTURES="$PWD/fixtures.rs"
python3 "$src/oracle/inputs.py"
for profile in debug release; do
    opts=()
    if [[ $profile == release ]]; then opts=(--release); fi
    (cd "$RUST_TREE" && cargo build --offline --locked -p exact-core "${opts[@]}")
    compiler=$(cd "$RUST_TREE" && rustup which rustc)
    "$compiler" --edition 2021 -C opt-level=3 -C panic=abort -C debug-assertions=$([[ $profile == debug ]] && echo yes || echo no) \
        --extern exact_core="$CARGO_TARGET_DIR/$profile/libexact_core.rlib" "$src/oracle/main.rs" -o "generate-$profile"
    "./generate-$profile"
done
