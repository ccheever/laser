mkdir -p "$dir/fallback"
python3 oracle/fallback.py "$dir/tests" "$dir/fallback-tests"
(
  cd "$RUST_TREE/game"
  cargo build --locked --offline -p exact-game-core -p exact-game-spatial -p exact-game-math -p exact-game-data --message-format=json |
    python3 "$here/oracle/artifacts.py" exact_game_core exact_game_spatial exact_game_data exact_game_math >"$dir/debug.args"
  deps=("@$dir/debug.args")
  CARGO_PKG_NAME=exact-game-spatial rustc --edition 2021 -O -C debug-assertions=yes -C overflow-checks=yes "${deps[@]}" --test "$dir/fallback-tests/spatial/main.rs" -o "$dir/harvest-fallback"
)
(cd "$dir/fallback"; "$dir/harvest-fallback" --test-threads=1 fallback::oversize) | tee "$dir/fallback-harvest.log"
"$dir/main" "$dir/fallback" | tee "$dir/fallback-native.log"
