source "$LANE_ROOT/lane-env.sh"
mkdir -p "$dir/extra"
python3 oracle/extra.py "$dir/tests" "$dir/extra-tests"
deps=(-L "dependency=$CARGO_TARGET_DIR/release/deps")
for d in "$CARGO_TARGET_DIR"/release/build/*/*/out; do
  if [[ -d $d ]]; then deps+=(-L "dependency=$d"); fi
done
for dep in core spatial data math; do
  deps+=(--extern "exact_game_$dep=$CARGO_TARGET_DIR/release/libexact_game_$dep.rlib")
done
(cd "$LANE_ROOT/rust/game"; CARGO_PKG_NAME=exact-game-spatial rustc --edition 2021 -O -C overflow-checks=yes "${deps[@]}" --test "$dir/extra-tests/spatial/main.rs" -o "$dir/harvest-more")
(cd "$dir/extra"; "$dir/harvest-more" --test-threads=1 bounds::exact_corners bounds::a_point_on bounds::a_box_about history::what_leaves history::a_tick_sees filtered::masks_refresh walks::a_ball_box extremes::what_is extremes::a_nearest_distance extremes::rays_of_any dense::a_dense_table) | tee "$dir/extra-harvest.log"
python3 oracle/additional.py "$dir/extra" >"$dir/additional-tests.lsrk"
cat "$dir/spatial.lsrk" oracle/script.lsrk oracle/invalid.lsrk >"$dir/narrow.lsrk"
grep -A2 '^pub fn test_space_extremes_' "$dir/additional-tests.lsrk" | sed '/^--$/d' >>"$dir/narrow.lsrk"
"$LASER" test "$dir/narrow.lsrk" --target=native64 2>&1 | tee "$dir/narrow.log"
sed 's/a.error=8/a.error=0/' "$dir/narrow.lsrk" >"$dir/narrow-mutant.lsrk"
if "$LASER" test "$dir/narrow-mutant.lsrk" >"$dir/narrow-mutant.log" 2>&1; then exit 1; fi
grep 'FAIL test_space_extremes_a_nearest' "$dir/narrow-mutant.log"
cat "$dir/spatial.lsrk" oracle/placement.lsrk oracle/script.lsrk oracle/invalid.lsrk >"$dir/additional.lsrk"
sed '/^pub fn test_space_extremes_/,$d' "$dir/additional-tests.lsrk" >>"$dir/additional.lsrk"
"$LASER" test "$dir/additional.lsrk" --target=native64 2>&1 | tee "$dir/extra.log"
