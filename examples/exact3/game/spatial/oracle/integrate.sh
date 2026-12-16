python3 "$here/oracle/guard.py" "$K_BINDINGS" >"$dir/probed.rs"
export K_BINDINGS="$dir/probed.rs"
tree="$dir/integration"
mkdir -p "$tree"
for dep in "$RUST_TREE"/*; do
  if [[ -d $dep && ${dep##*/} != game && ! -e $tree/${dep##*/} ]]; then ln -s "$dep" "$tree/"; fi
done
if [[ ! -d "$tree/game" ]]; then cp -R "$RUST_TREE/game" "$tree/game"; fi
cd "$tree/game"
cp "$RUST_TREE/game/spatial/src/"*.rs spatial/src/
patch -s -p1 < "$here/oracle/adapter/spatial.patch"
# Retain the exact data declarations and the patched sides binding only.
sed -n '1,/^impl Item {/ { /^impl Item {/!p; }; /^\/\/\/ The entries of one layer mask/,/^impl Growth {/ { /^impl Growth {/!p; }' spatial/src/members.rs >"$dir/member-values.rs"
cat "$dir/member-values.rs" "$here/oracle/adapter/members.rs" >spatial/src/members.rs
cat "$here/oracle/adapter/overlap.rs" "$here/oracle/adapter/pages.rs" >spatial/src/overlap.rs
cp "$here/oracle/adapter/cells.rs" spatial/src/cells.rs
cp "$here/oracle/adapter/search.rs" spatial/src/search.rs
cp "$here/oracle/adapter/near.rs" spatial/src/near.rs
sed "s/homes: Vec<(Key, u32)>/homes: Vec<[u32; 4]>/" spatial/src/query.rs >"$dir/homes.rs"
cp "$dir/homes.rs" spatial/src/query.rs
printf '\npub(crate) use refuse;\n' >>spatial/src/query.rs
patch -s -p1 < "$here/oracle/adapter/live.patch"
patch -s -p1 < "$here/oracle/adapter/query.patch"
patch -s -p1 < "$here/oracle/adapter/axis.patch"
patch -s -p1 < "$here/oracle/adapter/capability.patch"
patch -s -p1 < "$here/oracle/adapter/projection.patch"
cp "$here/oracle/adapter/readings.rs" spatial/examples/kept/readings.rs
cp "$here/oracle/check_readings.rs" spatial/examples/check_readings.rs
diff -r "$RUST_TREE/game/physics/2d" physics/2d
diff -r "$RUST_TREE/game/spatial/tests" spatial/tests
diff -r "$RUST_TREE/game/steer" steer
mkdir -p "$dir/glue"
echo 'pub mod shape {include!(env!("K_BINDINGS"));}' >"$dir/glue/game_k.rs"
rustc --edition 2021 --crate-type rlib -O "$dir/glue/game_k.rs" -L "native=$dir" -l static=spatial -o "$dir/glue/libgame_k.rlib"
export CARGO_TARGET_DIR="$dir/adapter-target" RUSTFLAGS="-L dependency=$dir/glue --extern game_k=$dir/glue/libgame_k.rlib" RUSTDOCFLAGS="-L dependency=$dir/glue --extern game_k=$dir/glue/libgame_k.rlib"
PORT_OBSERVE=1 cargo test --offline --locked --no-fail-fast -p exact-game-spatial -p exact-game-steer -- --show-output 2>&1 | tee "$dir/primary.log"
# Stop at entry so a disabled clock cannot leave a renderer spinning.
# Run every test executable, then pair each failure with its positive run.
if PORT_SKIP_K=1 PORT_STOP_AT_ENTRY=1 cargo test --offline --locked --no-fail-fast -p exact-game-spatial -p exact-game-steer >"$dir/bypass.log" 2>&1; then exit 1; fi
grep -q 'K entry disabled by port test' "$dir/bypass.log"
grep -q 'test result: FAILED' "$dir/bypass.log"
bash -eu -o pipefail "$here/oracle/disabled_live.sh"
bash -eu -o pipefail "$here/oracle/graph_integrate.sh"
if [[ ${CHECK_PHYSICS:-0} == 1 ]]; then
  cargo test --offline --locked --no-fail-fast -p exact-game-physics-2d 2>&1 | tee "$dir/physics.log"
fi
cargo run --release --offline --locked -p exact-game-spatial --example check_readings -- "$dir/lines.bin"
mkdir -p spatial/examples/reference
cp "$here/oracle/geometry.rs" spatial/examples/geometry.rs
cp "$RUST_TREE/game/spatial/src/shape.rs" spatial/examples/reference/
cargo run --release --offline --locked -p exact-game-spatial --example geometry
