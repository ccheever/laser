# Run from the driver's scratch directory.
python3 "$src/oracle/adapter/install.py"
(
    cd work
    rustc --edition 2024 --crate-name syntax_ffi --crate-type rlib "$K_ABI/syntax.rs" \
        -O -L "$here" -l static=syntax -o "$here/libsyntax_ffi.rlib" || exit 1
    export RUSTFLAGS="-L dependency=$here --extern syntax_ffi=$here/libsyntax_ffi.rlib"
    export RUSTDOCFLAGS="$RUSTFLAGS"
    export RUST_TEST_THREADS=2
    cargo test --offline --locked -p contract-syntax -p contract-validate
) > integrated.log 2>&1 || { tail -75 integrated.log | cut -c1-240; exit 1; }
grep -E 'Running |test result:' integrated.log
