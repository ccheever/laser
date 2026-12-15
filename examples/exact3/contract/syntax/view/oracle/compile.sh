# Emit normal object code for direct rustc consumers, including Apple ld.
export CARGO_PROFILE_RELEASE_LTO=false
(cd "$RUST_TREE" && cargo build --offline --locked --release --message-format=json -p contract-syntax) > artifacts.jsonl
python3 -B "$view/oracle/artifacts.py" > cargo.args
deps=()
while IFS= read -r -d '' arg; do
    deps+=("$arg")
done < cargo.args
count=${#deps[@]}
stock=${deps[count-3]}
motion=${deps[count-1]}
deps=("${deps[@]:0:count-4}")
compile_driver() {
    rustc --edition 2024 -O -C panic=abort "$view/oracle/$1.rs" "${deps[@]}" --extern "$stock" -o "$1"
}
