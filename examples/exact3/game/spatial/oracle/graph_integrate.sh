# Additional driver through the public adapter. Compare the complete
# emitted trace, including neighbor order, after running the stock suites.
cp -R "$dir/tests/spatial" spatial/tests/graph_abi
trap 'mv spatial/tests/graph_abi "$dir/graph-driver-$$"' EXIT
cargo test --offline --locked -p exact-game-spatial --test graph_abi capture::graph -- --exact --test-threads=1 2>&1 | tee "$dir/graph-integration.log"
cmp spatial/capture-graph "$dir/vectors/capture-graph"
cat "$here/oracle/sparse_ids.rs" >>spatial/tests/graph_abi/graph_edges.rs
PORT_OBSERVE=1 cargo test --offline --locked -p exact-game-spatial --test graph_abi graph_edges:: -- --show-output 2>&1 | tee "$dir/graph-edges.log"
PORT_OBSERVE=1 PORT_SMALL_PAGES=1 cargo test --offline --locked -p exact-game-spatial --test graph_abi -- capture::graph graph_edges:: --test-threads=1 --show-output >"$dir/migration.log" 2>&1 || { cat "$dir/migration.log"; exit 1; }
cmp spatial/capture-graph "$dir/vectors/capture-graph"
if PORT_SMALL_PAGES=1 PORT_SKIP_ENTRY=game_space_page_scan PORT_STOP_AT_ENTRY=1 cargo test --offline --locked -p exact-game-spatial --test graph_abi capture::graph -- --exact >"$dir/skip-pages.log" 2>&1; then exit 1; fi
grep -q 'skipped game_space_page_scan' "$dir/skip-pages.log"
grep -q 'test result: FAILED' "$dir/skip-pages.log"
if PORT_SKIP_K=1 cargo test --offline --locked -p exact-game-spatial --test graph_abi capture::graph -- --exact --test-threads=1 >"$dir/skip.log" 2>&1; then exit 1; fi
grep -q 'skipped game_space_graph_init' "$dir/skip.log"
grep -q 'test result: FAILED' "$dir/skip.log"
cp "$here/oracle/adapter/meter.rs" spatial/tests/graph_abi/meter.rs
PORT_OBSERVE=1 cargo test --offline --locked -p exact-game-spatial --test graph_abi work::a_refresh_reads_what_moved_and_a_query_what_it_reaches -- --exact --show-output 2>&1 | tee "$dir/meter-work.log"
mkdir -p spatial/examples/meter_abi
cp "$here/oracle/meter.rs" spatial/examples/meter_abi/main.rs
cp "$here/oracle/adapter/meter.rs" spatial/examples/meter_abi/body.rs
cargo run --offline --locked -p exact-game-spatial --example meter_abi -- "$dir/meter/integrated"
cmp "$dir/meter/data" "$dir/meter/integrated"
cp "$here/oracle/adapter/exact.rs" spatial/tests/graph_abi/exact.rs
PORT_OBSERVE=1 cargo test --offline --locked -p exact-game-spatial --test graph_abi extremes:: -- --test-threads=1 --show-output 2>&1 | tee "$dir/exact-integration.log"
# Repeat the original digest tests in the secondary driver with only the
# script module redirected to the K bindings.
cp "$here/oracle/adapter/script.rs" spatial/tests/graph_abi/swarm.rs
sed 's#../common/script.rs#swarm.rs#' "$RUST_TREE/game/spatial/tests/spatial/digest.rs" >spatial/tests/graph_abi/digest.rs
PORT_OBSERVE=1 cargo test --offline --locked -p exact-game-spatial --test graph_abi digest:: -- --test-threads=1 --show-output 2>&1 | tee "$dir/swarm-integration.log"
mkdir -p spatial/examples/reference
cp "$here/oracle/adapter/script.rs" spatial/examples/reference/script.rs
cp "$here/oracle/adapter/spatial_digest.rs" spatial/examples/digest_abi.rs
cargo run --release --offline --locked -p exact-game-spatial --example digest_abi >"$dir/digest-abi.txt"
cargo run --release --offline --locked -p exact-game-spatial --example spatial_digest >"$dir/digest-stock.txt"
cmp "$dir/digest-stock.txt" "$dir/digest-abi.txt"
bash -eu -o pipefail "$here/oracle/private_entries.sh"
python3 "$here/oracle/entries.py" primary.log migration.log graph-edges.log meter-work.log exact-integration.log swarm-integration.log private/adapter.out
