here="$PWD"
cd "$RUST_TREE/game"
cargo build --release --locked --offline -p exact-game-spatial -p exact-game-core -p exact-game-data -p exact-game-math --message-format=json |
  python3 "$here/oracle/artifacts.py" exact_game_core exact_game_spatial exact_game_data exact_game_math libm >"$dir/release.args"
deps=("@$dir/release.args")
mkdir -p "$dir/vectors"
python3 "$here/oracle/harvest.py" spatial/tests "$dir/tests"
python3 "$here/oracle/script.py" "$dir/tests"
CARGO_PKG_NAME=exact-game-spatial rustc --edition 2021 -O -C overflow-checks=yes "${deps[@]}" --test "$dir/tests/spatial/main.rs" -o "$dir/harvest"
cd "$dir/vectors"
: >script.words
"$dir/harvest" --test-threads=1 capture::graph digest::the_scripts edges:: extremes::every_answer answers::every_query answers::a_box_contains candidates:: layers:: batch:: bounds::a_box_holds
cd "$here"
