python3 -B "$group/oracle/adapter/install.py"
(
  cd work
  export CARGO_ENCODED_RUSTFLAGS=$'-L\x1f'"dependency=$here"$'\x1f--extern\x1f'"norm_ffi=$here/libnorm_ffi.rlib"
  export CARGO_ENCODED_RUSTDOCFLAGS="$CARGO_ENCODED_RUSTFLAGS"
  cargo test --offline --locked -p contract-syntax -p contract-validate
) >integrated.log 2>&1 || { tail -50 integrated.log; exit 1; }
grep -E 'Running |test result:' integrated.log
