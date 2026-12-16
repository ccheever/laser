python3 oracle/adapter/prepare.py
CE_FIELD_TRACE="$S/linked-fields" python3 -B oracle/suite.py run adapter "$S/adapter" -- \
  cargo test --workspace --offline --locked --no-fail-fast -- --test-threads=1
# Failures by name, against the stock suite's own (WORKAROUNDS lesson 7).
python3 -B oracle/suite.py same stock adapter rust-tests | tee "$S/suites.log"
(
  cd "$S/adapter"
  mkdir -p vectors
  rm -f vectors/*.bin vectors/*.data
  cargo run --release --offline --locked --bin observe > "$S/observe.log" 2>&1 || { tail -40 "$S/observe.log"; exit 1; }
)
python3 oracle/adapter/compare.py | tee "$S/compare.log"
