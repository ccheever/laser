#!/usr/bin/env bash
set -euo pipefail
pin=$(node -p "require(process.env.RUST_TREE+'/package.json').packageManager.split('@')[1]")
if [[ -n ${BUN:-} ]]; then export PATH="$(dirname "$BUN"):$PATH"
elif [[ -x "$HOME/.bun-$pin/bin/bun" ]]; then export PATH="$HOME/.bun-$pin/bin:$PATH"; fi
export POSE_CONSUME="$POSE/oracle/adapter/consume.rs" POSE_WIRE="$TMPDIR/wire.rs" POSE_ABI="$TMPDIR/abi/pose.rs"
cd "$RUST_TREE/game"
python3 "$POSE/oracle/libs.py" "$TMPDIR/cargo.jsonl" > "$TMPDIR/dependencies"
libs=()
while IFS= read -r lib; do libs+=("$lib"); done < "$TMPDIR/dependencies"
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
if cargo test --offline --locked -p exact-game-core --test suite -- --ignored fallback_contract::finding_ > "$TMPDIR/adapter-findings.log" 2>&1; then
    echo 'Unexpectedly passed both ignored upstream findings' >&2
    exit 1
fi
grep '^test result: FAILED. 1 passed; 1 failed' "$TMPDIR/adapter-findings.log"
cargo test --offline --locked -p exact-game-core --release --test suite -- --ignored fallback_contract::time_the_fallback_cells > "$TMPDIR/timing-case.log" 2>&1 || { tail -45 "$TMPDIR/timing-case.log"; exit 1; }
grep '^test result: ok. 1 passed;' "$TMPDIR/timing-case.log"
python3 "$POSE/oracle/adapter/calls.py"
