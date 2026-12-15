python3 "$group/oracle/adapter/install.py"
(
    cd work
    export RUSTFLAGS="-L dependency=$here --extern syntax_ffi=$here/libsyntax_ffi.rlib"
    export RUSTDOCFLAGS="$RUSTFLAGS"
    export RUST_TEST_THREADS=2
    cargo test --offline --locked --no-fail-fast -p contract-syntax -p contract-validate
) >integrated.log 2>&1 || { tail -70 integrated.log | cut -c1-240; exit 1; }
grep -E 'Running |test result:' integrated.log
