source /Users/ccheever/k-port/lanes/num/lane-env.sh
source "$LANE_ROOT/laser/examples/exact3/num/oracle/join.sh"
bash oracle/stock.sh > "$d/bench-stock.log" 2>&1
"$LASER" build "$d/num.lsrk" --release --lean --target=native64 --emit-abi "$d" --json > "$d/bench-build.json"
bash oracle/bind.sh
cd "$LANE_ROOT/rust"
compile_benchmark() {
    rustc --edition 2021 -Clto=thin -Ccodegen-units=1 -Cpanic=abort -O "$@" \
        "$LANE_ROOT/laser/examples/exact3/num/oracle/bench.rs" --extern num_k="$d/libnum_k.rlib" \
        --extern exact_num="$CARGO_TARGET_DIR/release/libexact_num.rlib" -o "$d/bench"
}
compile_benchmark
"$d/bench"
compile_benchmark --cfg memory
"$d/bench"
