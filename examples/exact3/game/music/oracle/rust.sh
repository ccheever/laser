here="$PWD"
cd "$RUST_TREE/game"
cargo build --release --locked --offline -p exact-game-music -p exact-game-core -p exact-game-audio --message-format=json |
  python3 "$here/oracle/artifacts.py" exact_game_core exact_game_music exact_game_audio libm >"$dir/release.args"
deps=("@$dir/release.args")
mkdir -p "$dir/vectors"
python3 "$here/oracle/harvest.py" music/tests/music.rs >"$dir/harvest.rs"
rustc --edition 2021 -O -C overflow-checks=yes "${deps[@]}" --test "$dir/harvest.rs" -o "$dir/harvest"
cd "$dir/vectors"
"$dir/harvest" --test-threads=1
cd "$here"
(cd "$RUST_TREE/game"; rustc --edition 2021 -O -C overflow-checks=yes "${deps[@]}" --test "$here/oracle/refusals.rs" -o "$dir/refusals")
MUSIC_TRACE="$dir/edges-reference.txt" "$dir/refusals" >"$dir/refusals-reference.log" || { cat "$dir/refusals-reference.log" >&2; exit 1; }
