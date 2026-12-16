python3 -B "$group/oracle/adapter/install.py"
(
  cd work
  export CARGO_ENCODED_RUSTFLAGS=$'-L\x1f'"dependency=$here"$'\x1f--extern\x1f'"inline_ffi=$here/libinline_ffi.rlib"
  export CARGO_ENCODED_RUSTDOCFLAGS="$CARGO_ENCODED_RUSTFLAGS" RUST_TEST_THREADS=2
  cargo test --offline --locked -p contract-syntax -p contract-validate
) >integrated.log 2>&1 || { tail -70 integrated.log; exit 1; }
grep -E 'Running |test result:' integrated.log
