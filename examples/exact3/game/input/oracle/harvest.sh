#!/usr/bin/env bash
set -euo pipefail
source /home/ccheever/k-port/lanes/game-input/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/game/input"
source oracle/env.sh
export TRACES="$(mktemp -d "$W/traces.XXXXXX")"
echo "$TRACES" > "$W/traces.path"
cd "$R"
cargo test --locked --offline -p exact-game-input > "$W/stock.log"
export CARGO_PKG_NAME=exact-game-input
args=(-C debug-assertions=yes --edition=2021 -C opt-level=1)
while read -r dir; do args+=(-L "dependency=$dir"); done < <(find "$CARGO_TARGET_DIR/debug" -type d \( -name out -o -name deps \))
for name in core data input; do
    lib=$(find "$CARGO_TARGET_DIR/debug" -name "libexact_game_$name-*.rlib" -print -quit)
    alias=exact_game_$name
    if [[ $name == input ]]; then alias=stock; fi
    args+=(--extern "$alias=$lib")
done
rustc "${args[@]}" --crate-type=rlib --crate-name recorder "$D/oracle/record.rs" -o "$W/librecorder.rlib"
for file in input/tests/*.rs "$D/oracle/extra.rs" "$D/oracle/validation.rs"; do
    export SUITE="$(basename "$file" .rs)"
    rustc "${args[@]}" --extern exact_game_input="$W/librecorder.rlib" --test "$file" -o "$W/rec-$SUITE"
    "$W/rec-$SUITE" --test-threads=1 > "$W/$SUITE.log"
    grep 'test result:' "$W/$SUITE.log"
done
python3 "$D/oracle/pack.py" "$TRACES"
