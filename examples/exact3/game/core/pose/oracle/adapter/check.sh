#!/bin/bash
set -euo pipefail
export POSE_ABI="$TMPDIR/abi/pose.rs"
cd "$RUST_TREE/game"
mapfile -t libs < <(python3 "$POSE/oracle/libs.py" "$TMPDIR/cargo.jsonl")
rustc --edition 2021 "$POSE/oracle/adapter/schema.rs" --extern exact_game_core="$CARGO_TARGET_DIR/debug/libexact_game_core.rlib" "${libs[@]}" -Lnative="$TMPDIR" -lstatic=pose -o "$TMPDIR/schema"
cd "$TMPDIR"
./schema > columns
python3 "$POSE/oracle/adapter/overlay.py"
export CARGO_TARGET_DIR="$TMPDIR/integrated-target" RUSTFLAGS="-Lnative=$TMPDIR"
cd integrated/game
for package in exact-game-core exact-game-drift; do
    cargo test --offline --locked -p "$package" > "$TMPDIR/$package.log" 2>&1 || { tail -50 "$TMPDIR/$package.log"; exit 1; }
    grep '^test result:' "$TMPDIR/$package.log"
done
