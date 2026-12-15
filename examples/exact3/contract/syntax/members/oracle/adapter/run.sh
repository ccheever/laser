python3 -B "$src/oracle/adapter/install.py"
(
  cd work
  export RUSTFLAGS="-L dependency=$here --extern members_ffi=$here/libmembers.rlib"
  export RUSTDOCFLAGS="$RUSTFLAGS"
  export RUST_TEST_THREADS=2
  cargo test --offline --locked -p contract-syntax -p contract-validate
) > integrated.log 2>&1 || { tail -65 integrated.log | cut -c1-260; exit 1; }
grep -E 'Running |test result:' integrated.log
(
  cd work
  export RUSTFLAGS="-L dependency=$here --extern members_ffi=$here/libmembers.rlib"
  cargo build --offline --locked -p contract-syntax
)
debug_deps=()
for dir in "$CARGO_TARGET_DIR"/debug/{deps,build/*/*/out}; do
    if [[ -d "$dir" ]]; then debug_deps+=(-L "dependency=$dir"); fi
done
rustc --edition 2024 "$src/oracle/vectors.rs" -L "dependency=$here" "${debug_deps[@]}" \
    --extern "contract_syntax=$CARGO_TARGET_DIR/debug/libcontract_syntax.rlib" -o adapted
./adapted > adapted.tsv
cmp answers.tsv adapted.tsv
