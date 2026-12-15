# Additional driver through the public adapter. Compare the complete
# emitted trace, including neighbor order, after running the stock suites.
cp -R "$dir/tests/spatial" spatial/tests/graph_abi
trap 'mv spatial/tests/graph_abi "$dir/graph-driver-$$"' EXIT
cargo test --offline --locked -p exact-game-spatial --test graph_abi capture::graph -- --exact --test-threads=1 2>&1 | tee "$dir/graph-integration.log"
cmp spatial/capture-graph "$dir/vectors/capture-graph"
cp "$here/oracle/adapter/meter.rs" spatial/tests/graph_abi/meter.rs
cargo test --offline --locked -p exact-game-spatial --test graph_abi work::a_refresh_reads_what_moved_and_a_query_what_it_reaches -- --exact 2>&1 | tee "$dir/meter-work.log"
mkdir -p spatial/examples/meter_abi
cp "$here/oracle/meter.rs" spatial/examples/meter_abi/main.rs
cp "$here/oracle/adapter/meter.rs" spatial/examples/meter_abi/body.rs
cargo run --offline --locked -p exact-game-spatial --example meter_abi -- "$dir/meter/integrated"
cmp "$dir/meter/data" "$dir/meter/integrated"
cp "$here/oracle/adapter/exact.rs" spatial/tests/graph_abi/exact.rs
cargo test --offline --locked -p exact-game-spatial --test graph_abi extremes:: -- --test-threads=1 2>&1 | tee "$dir/exact-integration.log"
