unset CS_WALK_SKIP CS_WALK_FIXED
./driver probe >reference.txt 2>spellings.log || { cat spellings.log; exit 1; }
cat spellings.log
# The adapter's in-crate tests must hold for stock Rust first.
python3 -B "$group/oracle/adapter/install.py" stock
# Flags naming this run force a fresh build: otherwise cargo may reuse a
# binary built from another scratch copy (dep-info keeps absolute paths).
(cd work && CARGO_ENCODED_RUSTFLAGS=$'-L\x1f'"dependency=$here" RUST_TEST_THREADS=2 \
  cargo test --offline --locked -p contract-syntax --lib walk_audit) >stock-audit.log 2>&1 || { tail -40 stock-audit.log; exit 1; }
grep -q 'Compiling contract-syntax' stock-audit.log
grep -E 'test result:' stock-audit.log
python3 -B "$group/oracle/adapter/install.py"
python3 -B "$group/oracle/adapter/bypass.py" inject
# The reference executable has already linked its unmodified bindings.
# Downstream Rust crates look up this exact stem in the dependency path.
rustc --edition 2024 --crate-name walk_ffi --crate-type rlib checked.rs -O -L "$here" -l static=walk -o "$here/libwalk_ffi.rlib"
(
  cd work || exit 1
  # Cargo's encoded form also preserves spaces in the scratch path.
  export CARGO_ENCODED_RUSTFLAGS=$'-L\x1f'"dependency=$here"$'\x1f--extern\x1f'"walk_ffi=$here/libwalk_ffi.rlib"
  export CARGO_ENCODED_RUSTDOCFLAGS="$CARGO_ENCODED_RUSTFLAGS" RUST_TEST_THREADS=2
  cargo test --offline --locked -p contract-syntax -p contract-validate || exit 1
  mkdir -p contract/syntax/examples || exit 1
  cp "$group/oracle/probe.rs" contract/syntax/examples/walk_probe.rs || exit 1
  cargo build --offline --locked -p contract-syntax --example walk_probe --message-format=json >"$here/probe.json"
) >integrated.log 2>&1 || { tail -80 integrated.log; exit 1; }
grep -E 'Running |test result:' integrated.log
python3 -B "$group/oracle/adapter/bypass.py" compare | tee bypass.log
