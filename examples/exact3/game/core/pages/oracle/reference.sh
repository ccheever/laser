#!/usr/bin/env bash
# Reproduce the column audit on stock Rust, independent of the adapter.
set -euo pipefail
export CARGO_PROFILE_RELEASE_LTO=false
g=$(cd "$(dirname "$0")" && pwd -P)
mkdir -p "${CARGO_TARGET_DIR:?}"
export CARGO_TARGET_DIR=$(realpath "$CARGO_TARGET_DIR")
w=$(mktemp -d "$CARGO_TARGET_DIR/stock.XXXXXXXX")
export TMPDIR="$w"
cd "${RUST_TREE:?}/game"
cargo build --offline --locked -p exact-game-core --release --message-format=json > "$w/release.jsonl"
libs=()
while IFS= read -r flag; do libs+=("$flag"); done < <(python3 "$g/deps.py" "$w/release.jsonl")
CARGO_PKG_NAME=exact-game-core rustc --edition 2021 --test -O -C debug-assertions=no \
    -C overflow-checks=yes "${libs[@]}" --extern exact_game_core="$CARGO_TARGET_DIR/release/libexact_game_core.rlib" \
    core/tests/cow_paging_020.rs -o "$w/cow"
"$w/cow"
