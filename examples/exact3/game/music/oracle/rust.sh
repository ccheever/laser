source "$LANE_ROOT/lane-env.sh"
here="$PWD"
cd "$LANE_ROOT/rust/game"
cargo build --release --locked --offline -p exact-game-music -p exact-game-core -p exact-game-audio
deps=()
for d in "$CARGO_TARGET_DIR"/release/build/*/*/out "$CARGO_TARGET_DIR"/release/deps; do
  if [[ -d $d ]]; then deps+=(-L "dependency=$d"); fi
done
for dep in core music audio; do
  deps+=(--extern "exact_game_$dep=$CARGO_TARGET_DIR/release/libexact_game_$dep.rlib")
done
mkdir -p "$dir/vectors"
python3 "$here/oracle/harvest.py" music/tests/music.rs >"$dir/harvest.rs"
rustc --edition 2021 -O -C overflow-checks=yes "${deps[@]}" --test "$dir/harvest.rs" -o "$dir/harvest"
cd "$dir/vectors"
"$dir/harvest" --test-threads=1
cd "$here"
