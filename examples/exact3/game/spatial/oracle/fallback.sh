source "$LANE_ROOT/lane-env.sh"
mkdir -p "$dir/fallback"
python3 oracle/fallback.py "$dir/tests" "$dir/fallback-tests"
(
  cd "$LANE_ROOT/rust/game"
  cargo build --locked --offline -p exact-game-core -p exact-game-spatial -p exact-game-math -p exact-game-data
  deps=()
  for d in "$CARGO_TARGET_DIR"/debug/build/*/*/out "$CARGO_TARGET_DIR"/debug/deps; do
    if [[ -d $d ]]; then deps+=(-L "dependency=$d"); fi
  done
  for dep in core spatial data math; do
    deps+=(--extern "exact_game_$dep=$CARGO_TARGET_DIR/debug/libexact_game_$dep.rlib")
  done
  CARGO_PKG_NAME=exact-game-spatial rustc --edition 2021 -O -C debug-assertions=yes -C overflow-checks=yes "${deps[@]}" --test "$dir/fallback-tests/spatial/main.rs" -o "$dir/harvest-fallback"
)
(cd "$dir/fallback"; "$dir/harvest-fallback" --test-threads=1 fallback::oversize) | tee "$dir/fallback-harvest.log"
"$dir/main" "$dir/fallback" | tee "$dir/fallback-native.log"
