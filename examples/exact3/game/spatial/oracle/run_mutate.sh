# Check the shorter traces before testing each seeded change.
sed '/^pub fn test_space_set_growth_is_counted_and_amortized/,$d' "$dir/runs.lsrk" >"$dir/run-sample.lsrk"
# The generated order begins with the large trace. Keep all definitions
# and the complete occupancy and linear-growth traces.
grep -A2 '^pub fn test_space_\(edits_name\|seeded_linear\|masks_grow\)' "$dir/runs.lsrk" | sed '/^--$/d' >>"$dir/run-sample.lsrk"
"$LASER" test "$dir/run-sample.lsrk" --target=native64 2>&1 | tee "$dir/run-sample.log"
sed 's/cost.masks=run.used==0/cost.masks=run.used!=0/' "$dir/run-sample.lsrk" >"$dir/run-mutant.lsrk"
if "$LASER" test "$dir/run-mutant.lsrk" --target=native64 >"$dir/run-mutant.log" 2>&1; then exit 1; fi
grep 'FAIL test_space_edits_name_only_run_occupancy_changes' "$dir/run-mutant.log"
sed 's/if linear: return 1/if linear: return 2/' "$dir/run-sample.lsrk" >"$dir/growth-mutant.lsrk"
if "$LASER" test "$dir/growth-mutant.lsrk" --target=native64 >"$dir/growth-mutant.log" 2>&1; then exit 1; fi
grep 'FAIL test_space_seeded_linear_growth_is_refused' "$dir/growth-mutant.log"
sed 's/budget.spares=budget.spares\*2/budget.spares=budget.spares*3/' "$dir/run-sample.lsrk" >"$dir/spare-mutant.lsrk"
if "$LASER" test "$dir/spare-mutant.lsrk" --target=native64 >"$dir/spare-mutant.log" 2>&1; then exit 1; fi
grep 'FAIL test_space_masks_grow_and_recycle' "$dir/spare-mutant.log"
sed 's/source=at+1/source=at/' "$dir/run-sample.lsrk" >"$dir/move_mutant.lsrk"
if "$LASER" test "$dir/move_mutant.lsrk" >"$dir/move_mutant.log" 2>&1; then exit 1; fi
grep 'FAIL test_space_member_callbacks' "$dir/move_mutant.log"
sed 's/if observed<mask:/if observed>mask:/' "$dir/run-sample.lsrk" >"$dir/find_mutant.lsrk"
if "$LASER" test "$dir/find_mutant.lsrk" >"$dir/find_mutant.log" 2>&1; then exit 1; fi
grep 'FAIL test_space_member_callbacks' "$dir/find_mutant.log"
