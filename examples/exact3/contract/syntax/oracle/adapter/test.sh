# Run from the driver's scratch directory.
python3 "$src/oracle/adapter/install.py" || exit 1
if [[ -n ${CS_CST:-} ]]; then
    python3 "$(dirname "$CS_CST")/install.py" || exit 1
fi
mkdir -p ffi
cat syntax.lsrk "$src/oracle/adapter/view.lsrk" > ffi/syntax.lsrk
export K_ABI="$here/ffi/abi"
(cd ffi && "$LASER" build syntax.lsrk --release --lean --target=native64 \
    --emit-abi "$K_ABI" --static-lib "$here/libsyntax.a") > ffi.log
(
    cd work
    rustc --edition 2024 --crate-name syntax_ffi --crate-type rlib "$K_ABI/syntax.rs" \
        -O -L "$here" -l static=syntax -o "$here/libsyntax_ffi.rlib" || exit 1
    export RUSTFLAGS="-L dependency=$here --extern syntax_ffi=$here/libsyntax_ffi.rlib"
    export RUSTDOCFLAGS="$RUSTFLAGS"
    export RUST_TEST_THREADS=2
    cargo test --offline --locked -j 1 -p contract-syntax -p contract-validate
) > integrated.log 2>&1 || { tail -75 integrated.log | cut -c1-240; exit 1; }
grep -E 'Running |test result:' integrated.log
source "$src/oracle/adapter/compare.sh" >projections.log 2>&1 || { tail -16 projections.log; exit 1; }
cat projections.log
