unset TREE_SKIP
# Run the same public/private behavior probes without the overlay first.
cp -R "$RUST_TREE/contract/syntax/src/." work/contract/syntax/src/
cat "$group_src/oracle/adapter/probes.rs" >> work/contract/syntax/src/ast.rs
(cd work && cargo test --offline --locked -p contract-syntax --lib ast::tree_probe) > stock.log 2>&1 || { tail -60 stock.log; exit 1; }
python3 -B "$group_src/oracle/adapter/trace.py"
rustc --edition 2024 --crate-name tree_ffi --crate-type rlib traced.rs \
    -O -L "$here" -l static=tree -o "$here/libtree_ffi.rlib"
mkdir integrated.calls dependent.calls comparison.calls probe.calls
(
    cd work
    export CARGO_ENCODED_RUSTFLAGS="-Ldependency=$here"$'\x1f'"--extern=tree_ffi=$here/libtree_ffi.rlib"
    export CARGO_ENCODED_RUSTDOCFLAGS="$CARGO_ENCODED_RUSTFLAGS"
    export RUST_TEST_THREADS=2
    compare_driver() {
        local status=0
        TREE_TRACE="$here/comparison.calls" cargo test --offline --locked -p contract --no-default-features --no-fail-fast --test pages --test tree_miswiring --test tree_contextual > "$here/$1.log" 2>&1 || status=$?
        echo "$status" > "$here/$1.status"
        grep -E 'test result:|^test .* FAILED$' "$here/$1.log" || { tail -40 "$here/$1.log"; exit 1; }
    }
    # Test additional targets against their stock results, including
    # known failures. Keep these traces out of the rung-three totals.
    cp "$RUST_TREE/contract/syntax/src/ast.rs" contract/syntax/src/ast.rs
    compare_driver stock-driver
    (cd "$here" && python3 -B "$group_src/oracle/adapter/install.py")
    TREE_TRACE="$here/integrated.calls" cargo test --offline --locked -p contract-syntax -p contract-validate > "$here/integrated.log" 2>&1 || { tail -80 "$here/integrated.log"; exit 1; }
    grep -E 'Running |test result:' "$here/integrated.log"
    TREE_TRACE="$here/dependent.calls" cargo test --offline --locked -p contract-analyze -p contract-types -p contract-lower > "$here/dependent.log" 2>&1 || { tail -80 "$here/dependent.log"; exit 1; }
    grep -E 'Running |test result:' "$here/dependent.log"
    TREE_TRACE="$here/dependent.calls" cargo test --offline --locked -p contract --no-default-features --test control_names --test declarative_routing_1209 --test llp1249_record_updates --test multi_window_1212 --test plan_bytes --test tree_it > "$here/driver.log" 2>&1 || { tail -80 "$here/driver.log"; exit 1; }
    grep -E 'Running |test result:' "$here/driver.log"
    compare_driver adapter-driver
    (cd "$here" && python3 -B "$group_src/oracle/adapter/compare.py")
    # Exercise private methods and the refusal-to-panic translation separately.
    cat "$group_src/oracle/adapter/probes.rs" "$group_src/oracle/adapter/abi_probes.rs" >> contract/syntax/src/ast.rs
    TREE_TRACE="$here/probe.calls" cargo test --offline --locked -p contract-syntax --lib ast::tree_probe > "$here/probe.log" 2>&1 || { tail -80 "$here/probe.log"; exit 1; }
    grep 'test result:' "$here/probe.log"
    cargo test --offline --locked -p contract-syntax --lib --no-run --message-format=json-render-diagnostics > "$here/probe-artifacts.jsonl" 2>>"$here/probe.log"
)
python3 -B "$group_src/oracle/adapter/skip.py"
