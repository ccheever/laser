cat "$dir/spatial.lsrk" oracle/graph_store.lsrk >"$dir/persistent.lsrk"
python3 oracle/replay.py "$dir/vectors" graph | sed 's/test_space_overlap/test_space_persist/;s/game_space_check_graph/game_space_persist/' >>"$dir/persistent.lsrk"
"$LASER" test "$dir/persistent.lsrk" 2>&1 | tee "$dir/persistent.log"
sed 's/if other!=id:/if other==id:/' "$dir/persistent.lsrk" >"$dir/erase_mutant.lsrk"
if "$LASER" test "$dir/erase_mutant.lsrk" >"$dir/erase_mutant.log" 2>&1; then exit 1; fi
grep 'FAIL test_space_persist' "$dir/erase_mutant.log"
sed 's/if need>as_u64(edges.len):/if need>=as_u64(edges.len):/' "$dir/persistent.lsrk" >"$dir/credit_mutant.lsrk"
if "$LASER" test "$dir/credit_mutant.lsrk" >"$dir/credit_mutant.log" 2>&1; then exit 1; fi
grep 'FAIL test_space_graph_loans' "$dir/credit_mutant.log"
sed 's/lo.y<=other_lo.y/lo.y<other_lo.y/' "$dir/persistent.lsrk" >"$dir/face_mutant.lsrk"
if "$LASER" test "$dir/face_mutant.lsrk" >"$dir/face_mutant.log" 2>&1; then exit 1; fi
grep 'FAIL test_space_shared_faces' "$dir/face_mutant.log"
grep 'FAIL test_space_retained_envelope' "$dir/face_mutant.log"
sed 's/as_u64(rows\[p+11\])<<32/as_u64(id)<<32/' "$dir/persistent.lsrk" >"$dir/slot_mutant.lsrk"
if "$LASER" test "$dir/slot_mutant.lsrk" >"$dir/slot_mutant.log" 2>&1; then exit 1; fi
grep 'FAIL test_space_sparse_graph_ids' "$dir/slot_mutant.log"
sed 's/status: 9, required: 0, used: 0/status: 8, required: 0, used: 0/' "$dir/persistent.lsrk" >"$dir/corner_mutant.lsrk"
if "$LASER" test "$dir/corner_mutant.lsrk" >"$dir/corner_mutant.log" 2>&1; then exit 1; fi
grep 'FAIL test_space_graph_corner_order' "$dir/corner_mutant.log"
