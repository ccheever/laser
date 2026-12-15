#!/usr/bin/env bash
set -euo pipefail
group_src=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/contract-tree"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
here=$(mktemp -d "$TMPDIR/run.XXXXXXXX")
cd "$here"
echo "$here"
python3 -B "$group_src/../oracle/join.py" "$here" lex tree
python3 -B "$group_src/oracle/schema.py"
"$LASER" verify joined.lsrk --lean --target=native64 >verify.log || { tail -30 verify.log; exit 1; }
grep 'LEAN ' verify.log
"$LASER" build joined.lsrk --release --lean --target=native64 --emit-abi "$here/abi" --static-lib "$here/libtree.a" >native.log
"$LASER" build joined.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_state_of >wasm.log
node "$group_src/oracle/wasm.js" | tee -a wasm.log
if [[ ${1:-} == build ]]; then exit 0; fi
if [[ ${1:-} == mutate ]]; then
    shift
    source "$group_src/oracle/mutate.sh" "$@"
fi
: "${RUST_TREE:?}"
rustc --version > rustc
python3 -B "$group_src/oracle/adapter/codec.py"
export TREE_CODEC="$here/tree_codec.rs"
python3 -B "$group_src/oracle/workspace.py"
(cd work && cargo build --offline --locked --release -p contract-syntax)
compile_tree() {
    local deps=() dir
    for dir in "$CARGO_TARGET_DIR"/release/build/*/*/out; do
        if [[ -d "$dir" ]]; then deps+=(-L "dependency=$dir"); fi
    done
    rustc --edition 2024 -O -C panic=abort -C lto=thin "$group_src/oracle/$1.rs" -L "dependency=$CARGO_TARGET_DIR/release/deps" \
      "${deps[@]}" --extern "contract_syntax=$CARGO_TARGET_DIR/release/libcontract_syntax.rlib" -L "$here" -l static=tree -o "$1"
}
export TREE_ABI="$here/abi/joined.rs"
if [[ ${1:-} == bench ]]; then
    compile_tree bench
    ./bench
    exit 0
fi
source "$group_src/oracle/harvest.sh"
compile_tree vectors
./vectors >vectors.lsrk
cmp vectors.lsrk "$group_src/oracle/vectors.lsrk"
cat joined.lsrk "$group_src/tests.lsrk" vectors.lsrk >checks.lsrk
"$LASER" test checks.lsrk 2>&1 | tee parity.log
python3 -B "$group_src/oracle/wasm.py" | tee suite.result
python3 -B "$group_src/oracle/mutations.py"
source "$group_src/oracle/adapter/run.sh"
python3 -B "$group_src/oracle/evidence.py"
