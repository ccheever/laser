set -euo pipefail
source "$NUM_DIR/oracle/join.sh"
bash oracle/stock.sh > "$d/bench-stock.log" 2>&1
"$LASER" build "$d/num.lsrk" --release --lean --target=native64 --emit-abi "$d" --json > "$d/bench-build.json"
bash oracle/bind.sh
cd "$RUST_TREE"
compile_benchmark() {
    rustc --edition 2021 -Clto=thin -Ccodegen-units=1 -Cpanic=abort -O "$@" \
        "$NUM_DIR/oracle/bench.rs" --extern num_k="$d/libnum_k.rlib" \
        --extern exact_num="$d/stock-target/release/libexact_num.rlib" -o "$d/bench"
}
compile_benchmark
"$d/bench"
compile_benchmark --cfg memory
"$d/bench"
