for mode in stock integrated; do
  if [[ "$mode" == integrated ]]; then python3 -B "$group/oracle/adapter/install.py"; fi
  python3 -B "$group/oracle/trace.py" "$mode"
  (
    cd work
    export CARGO_ENCODED_RUSTFLAGS=$'-L\x1f'"dependency=$work"$'\x1f--extern\x1f'"su=$work/libsu.rlib"
    export CARGO_ENCODED_RUSTDOCFLAGS="$CARGO_ENCODED_RUSTFLAGS" RUST_TEST_THREADS=1
    export SU_TRACE="$work/$mode.trace"
    : >"$SU_TRACE"
    cargo test --offline --locked -p contract-syntax -p contract-validate
  ) >"$mode.log" 2>&1 || { tail -60 "$mode.log"; exit 1; }
  grep 'test result:' "$mode.log"
done
cmp stock.trace integrated.trace
