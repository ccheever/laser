#!/usr/bin/env bash
set -euo pipefail
export CORE_RUST="$RUST_TREE/engine/core"
src="$CORE"
export FIXTURES="$PWD/fixtures.rs"
python3 "$src/oracle/inputs.py"
# Counter seeding needs module privacy. Keep the original module body
# byte-for-byte, with a second test driver in the same scope.
export PRIVATE_WINDOW="$PWD/private_window.rs"
{
    echo 'extern crate alloc;'
    echo 'mod private_window {'
    cat "$CORE_RUST/src/window2d.rs"
    cat "$src/oracle/exhaustion.rs"
    echo '}'
} > "$PRIVATE_WINDOW"
export PRIVATE_PAGES="$PWD/private_pages.rs"
printf '#[allow(dead_code)] #[path="%s/src/slot.rs"] mod slot;\n' "$CORE_RUST" > "$PRIVATE_PAGES"
for profile in debug release; do
    opts=()
    if [[ $profile == release ]]; then opts=(--release); fi
    (cd "$RUST_TREE" && cargo build --offline --locked -p exact-core "${opts[@]}")
    compiler=$(cd "$RUST_TREE" && rustup which rustc)
    "$compiler" --edition 2021 -C opt-level=3 -C panic=abort -C debug-assertions=$([[ $profile == debug ]] && echo yes || echo no) \
        --extern exact_core="$CARGO_TARGET_DIR/$profile/libexact_core.rlib" "$src/oracle/main.rs" -o "generate-$profile"
    "./generate-$profile"
done
python3 "$src/oracle/slot_images.py"
