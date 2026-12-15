source "$LANE_ROOT/lane-env.sh"
tree="$dir/integration"
mkdir -p "$tree"
for dep in "$LANE_ROOT/rust"/*; do
  if [[ -d $dep && ${dep##*/} != game && ! -e $tree/${dep##*/} ]]; then ln -s "$dep" "$tree/"; fi
done
if [[ ! -d "$tree/game" ]]; then cp -cR "$LANE_ROOT/rust/game" "$tree/game"; fi
cd "$tree/game"
cp "$LANE_ROOT/rust/game/spatial/src/"*.rs spatial/src/
patch -s -p1 < "$here/oracle/adapter/spatial.patch"
diff -r "$LANE_ROOT/rust/game/spatial/tests" spatial/tests
diff -r "$LANE_ROOT/rust/game/steer" steer
mkdir -p "$dir/glue"
echo 'pub mod shape {include!(env!("K_BINDINGS"));}' >"$dir/glue/game_k.rs"
rustc --edition 2021 --crate-type rlib -O "$dir/glue/game_k.rs" -L "native=$dir" -l static=spatial -o "$dir/glue/libgame_k.rlib"
export CARGO_TARGET_DIR="$dir/adapter-target" RUSTFLAGS="-L dependency=$dir/glue --extern game_k=$dir/glue/libgame_k.rlib" RUSTDOCFLAGS="-L dependency=$dir/glue --extern game_k=$dir/glue/libgame_k.rlib"
cargo test --offline --locked --no-fail-fast -p exact-game-spatial -p exact-game-steer
mkdir -p spatial/examples/reference
cp "$here/oracle/geometry.rs" spatial/examples/geometry.rs
cp "$LANE_ROOT/rust/game/spatial/src/shape.rs" spatial/examples/reference/
cargo run --release --offline --locked -p exact-game-spatial --example geometry
