python3 -B "$group_src/oracle/adapter/install.py"
rustc --edition 2024 --crate-name tree_ffi --crate-type rlib "$TREE_ABI" \
    -O -L "$here" -l static=tree -o "$here/libtree_ffi.rlib"
(
    cd work
    export CARGO_ENCODED_RUSTFLAGS="-Ldependency=$here"$'\x1f'"--extern=tree_ffi=$here/libtree_ffi.rlib"
    export CARGO_ENCODED_RUSTDOCFLAGS="$CARGO_ENCODED_RUSTFLAGS"
    export RUST_TEST_THREADS=2
    cargo test --offline --locked -p contract-syntax -p contract-validate
) > integrated.log 2>&1 || { tail -80 integrated.log; exit 1; }
grep -E 'Running |test result:' integrated.log
