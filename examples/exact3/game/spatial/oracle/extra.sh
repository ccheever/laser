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
(cd "$dir/extra"; "$dir/harvest-more" --test-threads=1 bounds::exact_corners bounds::a_point_on bounds::a_box_about history::what_leaves history::a_tick_sees filtered::masks_refresh walks::a_ball_box extremes::what_is dense::a_dense_table) | tee "$dir/extra-harvest.log"
cat "$dir/spatial.lsrk" oracle/placement.lsrk oracle/invalid.lsrk oracle/script.lsrk >"$dir/additional.lsrk"
python3 oracle/additional.py "$dir/extra" >>"$dir/additional.lsrk"
"$LASER" test "$dir/additional.lsrk" --target=native64 2>&1 | tee "$dir/extra.log"
