python3 -B "$g/oracle/adapter/codec.py"
python3 -B "$g/oracle/adapter/install.py"
source "$g/oracle/bind.sh"
(
  cd work
  export RUSTFLAGS="-L dependency=$here --extern syntax_ffi=$here/libsyntax_ffi.rlib"
  export RUSTDOCFLAGS="$RUSTFLAGS"
  export RUST_TEST_THREADS=2
  cargo test --offline --locked --no-fail-fast -p contract-syntax -p contract-validate
) >integrated.log 2>&1 || { tail -60 integrated.log | cut -c1-245; exit 1; }
grep -E 'Running |test result:' integrated.log
