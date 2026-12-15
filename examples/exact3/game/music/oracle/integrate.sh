source "$LANE_ROOT/lane-env.sh"
# Isolate the replacement and leave all test and dependent sources unchanged.
tree="$dir/integration"
mkdir -p "$tree"
for dep in "$LANE_ROOT/rust"/*; do
  if [[ -d $dep && ${dep##*/} != game && ! -e $tree/${dep##*/} ]]; then ln -s "$dep" "$tree/"; fi
done
if [[ ! -d $tree/game ]]; then cp -cR "$LANE_ROOT/rust/game" "$tree/game"; fi
base="$LANE_ROOT/rust/game/music/src"
{
  sed -n '5,8p;23,/^impl Exm1Header {/ { /^impl Exm1Header {/!p; }' "$base/codec.rs"
  sed -n '4,/^\/\/\/ Exact integer/ { /^\/\/\/ Exact integer/!p; }' "$base/scheduler.rs"
} >"$tree/game/music/src/values.rs"
cp "$here/oracle/adapter/lib.rs" "$tree/game/music/src/lib.rs"
diff -r "$LANE_ROOT/rust/game/music/tests" "$tree/game/music/tests"
diff -r "$LANE_ROOT/rust/game/player" "$tree/game/player"
cd "$tree/game"
export CARGO_TARGET_DIR="$dir/adapter-target" RUSTFLAGS="-L native=$dir -l static=music"
cargo test --release --locked --offline -p exact-game-music -p exact-game-audio-player --features music
