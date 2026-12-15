mkdir -p "$dir/selection"
python3 oracle/selection.py "$RUST_TREE/game/spatial/tests" "$dir/selection/tests"
(
  cd "$RUST_TREE/game"
  CARGO_PKG_NAME=exact-game-spatial rustc --edition 2021 -O -C debug-assertions=yes -C overflow-checks=yes "@$dir/debug.args" --test "$dir/selection/tests/spatial/main.rs" -o "$dir/selection/trace"
  cd "$dir/selection"
  ./trace --test-threads=1 --nocapture selection::
) 2>&1 | tee "$dir/selection-harvest.log"
cat "$dir/spatial.lsrk" oracle/selection.lsrk >"$dir/selection_check.lsrk"
python3 oracle/selection_vectors.py "$dir/selection" >>"$dir/selection_check.lsrk"
"$LASER" test "$dir/selection_check.lsrk" --pilot-fuel 200000000 2>&1 | tee "$dir/selection.log"
# An unconditional quick-gap filter erases the seeded ExactEach failure.
sed 's/not force and x\*x+y\*y+z\*z>f.room/x*x+y*y+z*z>f.room/' "$dir/selection_check.lsrk" >"$dir/selection_mutant.lsrk"
if "$LASER" test "$dir/selection_mutant.lsrk" --pilot-fuel 200000000 >"$dir/selection_mutant.log" 2>&1; then exit 1; fi
grep 'FAIL test_space_selection_64000_16_0_1' "$dir/selection_mutant.log"
