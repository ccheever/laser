python3 -B "$group_src/oracle/adapter/install.py"
python3 -B "$group_src/oracle/adapter/trace.py"
rustc --edition 2024 --crate-name tree_ffi --crate-type rlib traced.rs \
    -O -L "$here" -l static=tree -o "$here/libtree_ffi.rlib"
mkdir integrated.calls probe.calls
(
    cd work
    export CARGO_ENCODED_RUSTFLAGS="-Ldependency=$here"$'\x1f'"--extern=tree_ffi=$here/libtree_ffi.rlib"
    export CARGO_ENCODED_RUSTDOCFLAGS="$CARGO_ENCODED_RUSTFLAGS"
    export RUST_TEST_THREADS=2
    TREE_TRACE="$here/integrated.calls" cargo test --offline --locked -p contract-syntax -p contract-validate > "$here/integrated.log" 2>&1 || { tail -80 "$here/integrated.log"; exit 1; }
    grep -E 'Running |test result:' "$here/integrated.log"
    # Exercise private methods and the refusal-to-panic translation separately.
    cat "$group_src/oracle/adapter/probes.rs" >> contract/syntax/src/ast.rs
    TREE_TRACE="$here/probe.calls" cargo test --offline --locked -p contract-syntax --lib ast::tree_probe > "$here/probe.log" 2>&1 || { tail -80 "$here/probe.log"; exit 1; }
    grep 'test result:' "$here/probe.log"
)
