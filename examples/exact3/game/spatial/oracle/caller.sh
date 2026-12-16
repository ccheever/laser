# Use the unmodified debug crate with an observer on the original caller.
# Seeded runs stop at the first divergence from the brute-force oracle.
work=$(mktemp -d "$dir/caller.XXXXXXXX")
python3 oracle/caller_harvest.py "$dir/tests" "$work/tests"
(
  cd "$RUST_TREE/game"
  CARGO_PKG_NAME=exact-game-spatial rustc --edition 2021 -O -C debug-assertions=yes -C overflow-checks=yes "@$dir/debug.args" --test "$work/tests/spatial/main.rs" -o "$work/trace"
  cd "$work"
  ./trace --test-threads=1 candidates::
) | tee "$dir/caller-harvest.log"
cmp "$work/candidates-a_caller_tests_its_own_shapes_while_reading_the_world" "$dir/vectors/candidates-a_caller_tests_its_own_shapes_while_reading_the_world"
cmp "$work/candidates-candidates_are_the_boxes_a_request_touches" "$dir/vectors/candidates-candidates_are_the_boxes_a_request_touches"
cat "$dir/spatial.lsrk" oracle/caller.lsrk >"$dir/caller_check.lsrk"
python3 oracle/caller_vectors.py "$work" balls >>"$dir/caller_check.lsrk"
"$LASER" test "$dir/caller_check.lsrk" --pilot-fuel 40000000 2>&1 | tee "$dir/caller.log"
sed 's/))-row.radius/))+row.radius/' "$dir/caller_check.lsrk" >"$dir/caller_mutant.lsrk"
if "$LASER" test "$dir/caller_mutant.lsrk" --pilot-fuel 40000000 >"$dir/caller_mutant.log" 2>&1; then exit 1; fi
grep -m1 'FAIL test_space_caller_' "$dir/caller_mutant.log"
for seed in nearest candidates; do
  cat "$dir/spatial.lsrk" oracle/replay.lsrk >"$dir/$seed.normal.lsrk"
  python3 oracle/caller_vectors.py "$work" "$seed" >>"$dir/$seed.normal.lsrk"
  if [[ $seed == nearest ]]; then
    change='s/value: pick.far, k: q.k/value: pick.near, k: q.k/'
  else
    change='s/every: data.read_u32_le(at+36)!=0/every: true/'
  fi
  sed "$change" "$dir/$seed.normal.lsrk" >"$dir/$seed.seed.lsrk"
  "$LASER" test "$dir/$seed.seed.lsrk" --pilot-fuel 40000000 2>&1 | tee "$dir/$seed.seed.log"
  if "$LASER" test "$dir/$seed.normal.lsrk" --pilot-fuel 40000000 >"$dir/$seed.normal.log" 2>&1; then exit 1; fi
  grep -m1 "FAIL test_space_seed_$seed" "$dir/$seed.normal.log"
done
