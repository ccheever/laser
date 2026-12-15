#!/bin/bash
# Migration reports include visited only with debug assertions.
set -euo pipefail
out=$1
adapter=$(cd "$(dirname "$0")" && pwd -P)
export CARGO_TARGET_DIR="$out/stock-target" CARGO_PROFILE_DEV_DEBUG=0
unset CARGO_ENCODED_RUSTFLAGS CARGO_ENCODED_RUSTDOCFLAGS SAVES_ABI SAVES_LABELS
cd "$RUST_TREE/game"
cargo build --offline --locked --lib -p exact-game-core --message-format=json > "$out/stock-artifacts"
python3 "$adapter/../link.py" "$out/stock-artifacts" exact_game_core > "$out/stock-libs"
