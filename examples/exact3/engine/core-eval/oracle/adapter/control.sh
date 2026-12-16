# Mutate only the generated test workspace, then regenerate it before integration.
python3 oracle/adapter/prepare.py
python3 oracle/adapter/skip.py | tee "$S/skipped.log"
tests=(audit_live_order audit_recursive_validation audit_access_guard)
if (cd "$S/adapter" && CE_SKIP="*" cargo test -p exact-core-eval@0.1.1 --offline --locked --lib --test zz_abi --no-fail-fast -- --exact --test-threads=1 "${tests[@]}") > "$S/control.log" 2>&1; then
  echo 'The check accepted a facade that never called K' >&2
  exit 1
fi
for test in "${tests[@]}"; do
  grep -q "^test $test .* FAILED" "$S/control.log" || { tail -40 "$S/control.log"; exit 1; }
done
for reason in 'expected strict order' 'recursive mismatch' 'missing access refusal'; do
  grep -q "$reason" "$S/control.log" || { tail -40 "$S/control.log"; exit 1; }
done
echo 'refused skip-K facade' | tee -a "$S/skipped.log"
printf 'refused %s\n' "${tests[@]}" | tee -a "$S/skipped.log"
# One binding at a time: every binding the facade uses must be load-bearing.
python3 -B oracle/adapter/each.py > "$S/each.log" || { grep -v '^refused' "$S/each.log"; exit 1; }
tail -1 "$S/each.log" | tee -a "$S/skipped.log"
