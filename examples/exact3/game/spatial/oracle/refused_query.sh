# Inject a refusal at the callee, without changing the caller or process
# allocator. Use an otherwise valid request for a new envelope.
sed -e 's/k: q.k, credit: q.k/k: q.k, credit: 0/' -e '/^fn game_space_query(/,/^$/s/if err!=0: return err/if err!=0: return err\
	if q.kind==1: return 9/' "$dir/spatial.lsrk" >"$dir/refused.lsrk"
cat oracle/refused_query.lsrk >>"$dir/refused.lsrk"
"$LASER" test "$dir/refused.lsrk" 2>&1 | tee "$dir/refused.log"
sed '/let ask=game_space_overlaps/,/if not game_space_connect/s/if result.error!=0: break/if false: break/' "$dir/refused.lsrk" >"$dir/refusal_mutant.lsrk"
if "$LASER" test "$dir/refusal_mutant.lsrk" >"$dir/refusal_mutant.log" 2>&1; then exit 1; fi
grep 'FAIL test_space_overlap_query_refused' "$dir/refusal_mutant.log"

sed '/if q.kind==5 and not game_space_far/s/return false/return true/' "$dir/refused.lsrk" >"$dir/far_mutant.lsrk"
if "$LASER" test "$dir/far_mutant.lsrk" >"$dir/far_mutant.log" 2>&1; then exit 1; fi
grep 'FAIL test_space_far_refused' "$dir/far_mutant.log"
