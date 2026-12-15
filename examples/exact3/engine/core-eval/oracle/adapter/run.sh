python3 oracle/adapter/prepare.py
(cd "$S/adapter" && cargo test --workspace --offline --locked -- --test-threads=1) | tee "$S/adapter.log"
