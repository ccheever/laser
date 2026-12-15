set -euo pipefail
cd "$RUST_TREE/game"
cargo build --offline --locked --release -p exact-game-core --message-format=json > "$w/stock-release.jsonl"
libs=()
while IFS= read -r flag; do libs+=("$flag"); done < <(python3 "$g/oracle/deps.py" "$w/stock-release.jsonl")
cd "$w"
cp "$g/oracle/decode.rs" .
PAGES_ABI="$w/abi/pages.rs" rustc --edition 2021 -O -C overflow-checks=yes "${libs[@]}" -Lnative="$w" -lstatic=pages \
    --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" decode.rs -o decode
./decode | tee decode.log
