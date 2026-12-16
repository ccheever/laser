python3 "$group/oracle/adapter/install.py"
(
  cd work
  export CARGO_ENCODED_RUSTFLAGS=$'-L\x1f'"dependency=$TMPDIR"$'\x1f--extern\x1f'"format_ffi=$TMPDIR/libformat_ffi.rlib"
  export CARGO_ENCODED_RUSTDOCFLAGS="$CARGO_ENCODED_RUSTFLAGS"
  cargo test --offline --locked --no-fail-fast -p contract-syntax -p contract-validate
) >integrated.log 2>&1 || { tail -60 integrated.log; exit 1; }
grep 'test result:' integrated.log
