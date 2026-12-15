source "$LANE_ROOT/lane-env.sh"
here="$PWD"
cd "$LANE_ROOT/rust/game"
cargo build --release --locked --offline -p exact-game-spatial -p exact-game-core -p exact-game-data -p exact-game-math
deps=()
for d in "$CARGO_TARGET_DIR"/release/build/*/*/out "$CARGO_TARGET_DIR"/release/deps; do
  if [[ -d $d ]]; then deps+=(-L "dependency=$d"); fi
done
for dep in core spatial data math; do
  deps+=(--extern "exact_game_$dep=$CARGO_TARGET_DIR/release/libexact_game_$dep.rlib")
done
mkdir -p "$dir/vectors"
python3 "$here/oracle/harvest.py" spatial/tests "$dir/tests"
python3 "$here/oracle/script.py" "$dir/tests"
CARGO_PKG_NAME=exact-game-spatial rustc --edition 2021 -O -C overflow-checks=yes "${deps[@]}" --test "$dir/tests/spatial/main.rs" -o "$dir/harvest"
cd "$dir/vectors"
: >script.words
"$dir/harvest" --test-threads=1 capture::graph digest::the_scripts edges:: extremes::every_answer answers::every_query answers::a_box_contains candidates:: layers:: batch:: bounds::a_box_holds
cd "$here"
