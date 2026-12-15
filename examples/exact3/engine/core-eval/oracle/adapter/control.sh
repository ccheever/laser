# Mutate only the generated test workspace, then regenerate it before integration.
python3 oracle/adapter/prepare.py
python3 oracle/adapter/skip.py | tee "$S/skipped.log"
if (cd "$S/adapter" && cargo test --offline --locked --test zz_abi audit_live_order -- --exact) > "$S/control.log" 2>&1; then
  echo 'The check accepted a facade that never called K' >&2
  exit 1
fi
grep -q '^test audit_live_order .* FAILED' "$S/control.log" && grep -q 'expected strict order' "$S/control.log" || {
  tail -30 "$S/control.log"
  exit 1
}
echo 'refused skip-K facade' | tee -a "$S/skipped.log"
