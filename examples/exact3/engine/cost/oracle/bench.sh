# Run only after staging the unchanged cost source.
cp oracle/bench.rs "$EC_WORK/engine/cost/examples/ec_bench.rs"
export EC_BINDINGS="$EC_DIR/abi/cost.rs"
clang -std=c11 -ffp-contract=off -O3 -c "$EC_DIR/abi/cost.c" -o "$EC_DIR/cost.o"
(cd "$EC_WORK" && cargo rustc --offline --locked --release -p exact-engine-cost --example ec_bench -- -C "link-arg=$EC_DIR/cost.o")
"$CARGO_TARGET_DIR/release/examples/ec_bench"
