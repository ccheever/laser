set -euo pipefail
cd "$RUST_TREE/game"
libs=()
while IFS= read -r flag; do libs+=("$flag"); done < <(python3 "$g/oracle/deps.py" "$w/cargo.jsonl")
cp "$g/oracle/numeric.rs" "$w"
BOUND_ABI="$w/abi/bridge.rs" PAGES_ABI="$w/abi/pages.rs" rustc --edition 2021 -C opt-level=1 -C overflow-checks=yes \
    "${libs[@]}" -Lnative="$w" -lstatic=pages --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" "$w/numeric.rs" -o "$w/numeric"
cd "$w"
./numeric | tee numeric.log
BOUND_ABI="$w/abi/bridge.rs" PAGES_ABI="$w/abi/pages.rs" rustc --edition 2021 -C opt-level=1 -C overflow-checks=yes \
    "${libs[@]}" -Lnative="$w" -lstatic=pages --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" "$g/oracle/block_test.rs" -o "$w/block_test"
./block_test | tee blocks.log
