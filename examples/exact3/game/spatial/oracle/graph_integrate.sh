# Additional driver through the public adapter. Compare the complete
# emitted trace, including neighbor order, after running the stock suites.
cp -R "$dir/tests/spatial" spatial/tests/graph_abi
trap 'mv spatial/tests/graph_abi "$dir/graph-driver-$$"' EXIT
cargo test --offline --locked -p exact-game-spatial --test graph_abi capture::graph -- --exact --test-threads=1 2>&1 | tee "$dir/graph-integration.log"
cmp spatial/capture-graph "$dir/vectors/capture-graph"
