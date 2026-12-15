motion=$(python3 -B "$src/oracle/motion.py" "$here/release.jsonl")
deps=()
for dir in "$CARGO_TARGET_DIR"/release/{deps,build/*/*/out}; do
    if [[ -d "$dir" ]]; then deps+=(-L "dependency=$dir"); fi
done
compile_driver() {
    local driver=$1
    shift
    (cd "$RUST_TREE"
     rustc --edition 2024 -O -C panic=abort "$src/oracle/$driver.rs" "${deps[@]}" \
       --extern "contract_syntax=$CARGO_TARGET_DIR/release/libcontract_syntax.rlib" "$@" -o "$here/$driver")
}
