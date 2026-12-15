source "$LANE_ROOT/lane-env.sh"
# Use complete small captured worlds so every mutant exercises the same
# set without recompiling the multi-megabyte full replay for each change.
cat "$dir/spatial.lsrk" order_tests.lsrk roots.lsrk oracle/placement.lsrk oracle/replay.lsrk "$dir/graph-test.lsrk" >"$dir/sample.lsrk"
grep -A2 -E '^pub fn test_space_(box_0|roots_0)\(' "$dir/portable.lsrk" | sed '/^--$/d' >>"$dir/sample.lsrk"
grep -A2 -E '^pub fn test_space_(layers_[a-z_]+[01]|answers_every0|candidates_candidates0)\(' "$dir/vectors.lsrk" | sed '/^--$/d' >>"$dir/sample.lsrk"
"$LASER" test "$dir/sample.lsrk" 2>&1 | tee "$dir/sample.log"
python3 oracle/mutate.py "$dir" "$dir/sample.lsrk" | tee "$dir/mutations.log"
