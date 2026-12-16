python3 oracle/adapter/prepare.py
(cd "$S/adapter" && CE_FIELD_TRACE="$S/linked-fields" cargo test --workspace --offline --locked -- --test-threads=1) | tee "$S/adapter.log"
(
  cd "$S/adapter"
  mkdir -p vectors
  rm -f vectors/*.bin vectors/*.data
  cargo run --release --offline --locked --bin observe > "$S/observe.log" 2>&1 || { tail -40 "$S/observe.log"; exit 1; }
)
python3 oracle/adapter/compare.py | tee "$S/compare.log"
