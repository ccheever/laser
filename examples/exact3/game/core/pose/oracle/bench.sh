#!/usr/bin/env bash
set -euo pipefail
export POSE_ABI="$TMPDIR/abi/pose.rs"
cd "$RUST_TREE/game"
cargo build --offline --locked --release -p exact-game-math --message-format=json > "$TMPDIR/bench.jsonl"
python3 "$POSE/oracle/libs.py" "$TMPDIR/bench.jsonl" > "$TMPDIR/dependencies"
libs=()
while IFS= read -r lib; do libs+=("$lib"); done < "$TMPDIR/dependencies"
rustc --edition 2021 -O -C overflow-checks=yes -C codegen-units=1 "$POSE/oracle/bench.rs" \
    --extern exact_game_math="$CARGO_TARGET_DIR/release/libexact_game_math.rlib" \
    "${libs[@]}" -Lnative="$TMPDIR" -lstatic=pose -o "$TMPDIR/bench"
cd "$TMPDIR"
python3 "$POSE/oracle/bench.py" | tee bench.csv
