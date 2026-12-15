#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
export TRACES="$(mktemp -d "$W/traces.XXXXXX")"
echo "$TRACES" > "$W/traces.path"
cd "$R"
cargo test --locked --offline -p exact-game-input > "$W/stock.log"
export CARGO_PKG_NAME=exact-game-input
stock_artifacts debug
python3 "$D/oracle/artifacts.py" "$W/debug.jsonl" exact_game_core exact_game_data stock=exact_game_input > "$W/recorder-args"
args=(-C debug-assertions=yes --edition=2021 -C opt-level=1 @"$W/recorder-args")
rustc "${args[@]}" --crate-type=rlib --crate-name recorder "$D/oracle/record.rs" -o "$W/librecorder.rlib"
for file in input/tests/*.rs "$D/oracle/extra.rs" "$D/oracle/validation.rs"; do
    export SUITE="$(basename "$file" .rs)"
    rustc "${args[@]}" --extern exact_game_input="$W/librecorder.rlib" --test "$file" -o "$W/rec-$SUITE"
    "$W/rec-$SUITE" --test-threads=1 > "$W/$SUITE.log"
    grep 'test result:' "$W/$SUITE.log"
done
python3 "$D/oracle/pack.py" "$TRACES"
