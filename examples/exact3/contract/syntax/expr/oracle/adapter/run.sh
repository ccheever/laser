python3 -B "$g/oracle/adapter/codec.py"
python3 -B "$g/oracle/adapter/install.py"
source "$g/oracle/generated.sh"
(
  cd work
  sep=$'\x1f'
  export CARGO_ENCODED_RUSTFLAGS="-L${sep}dependency=$here${sep}--extern${sep}syntax_ffi=$here/libsyntax_ffi.rlib"
  export CARGO_ENCODED_RUSTDOCFLAGS="$CARGO_ENCODED_RUSTFLAGS"
  export RUST_TEST_THREADS=2
  cargo test --offline --locked --no-fail-fast -p contract-syntax -p contract-validate
) >integrated.log 2>&1 || { tail -60 integrated.log | cut -c1-245; exit 1; }
grep -E 'Running |test result:' integrated.log
