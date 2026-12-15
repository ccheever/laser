#!/usr/bin/env bash
set -euo pipefail
source "$LANE_ROOT/lane-env.sh"
export TMPDIR="$LANE_ROOT/scratch"
src="$LANE_ROOT/laser/examples/exact3/contract/syntax"
here=$(mktemp -d "$TMPDIR/syntax.XXXXXXXX")
echo "$here"
cd "$LANE_ROOT/rust"
cp "$KPORT/compiler-pin" "$here/compiler-pin"
cp "$KPORT/exact3-pin" "$here/exact3-pin"
rustc --version > "$here/rustc"
cargo build --offline --locked --release -p contract-syntax
cd "$here"
source "$src/oracle/compile.sh"
if [[ $# == 0 ]]; then
    python3 "$src/oracle/harvest.py" setup
    export CS_CAPTURE="$here/harvest.bin"
    (cd work && cargo test --offline --locked -p contract-syntax) > harvest.log 2>&1 || { tail -60 harvest.log | cut -c1-240; exit 1; }
    unset CS_CAPTURE
    python3 "$src/oracle/harvest.py" collect | tee harvest.txt
    compile_driver vectors
    ./vectors | tee vectors.txt
    compile_driver types
    ./types | tee types.txt
    ./types ranges > debug_ranges.lsrk
    cmp debug_ranges.lsrk "$src/lex/debug_ranges.lsrk"
    compile_driver queries
    ./queries > query_data.lsrk
elif [[ $# != 1 || "$1" != bench ]]; then
    echo "usage: ./check.sh [bench]" >&2
    exit 2
fi
cat "$src"/vendor/base/{text,number}.lsrk "$src"/shared.lsrk "$src"/lex/{grammar_table,text,lib,debug_ranges,type_display,lex_raw,literals,rows,cook,lexer,queries}.lsrk | expand -i -t 2 > syntax.lsrk
export K_ABI="$here/abi"
link_driver() {
    compile_driver "$@" -L "$here" -l static=syntax
}
if [[ $# == 0 ]]; then
    python3 "$src/oracle/replay.py" | tee pilot.txt
    cat syntax.lsrk "$src/lex/tests.lsrk" query_data.lsrk "$src/oracle/replay.lsrk" replay_data.lsrk "$src/oracle/type_replay.lsrk" type_data.lsrk > cases.lsrk
    "$LASER" test cases.lsrk 2>&1 | tee parity.log
    python3 "$src/oracle/corpus.py" | tee corpus.log
    python3 -u "$src/oracle/mutate.py" | tee mutations.log
fi
"$LASER" verify syntax.lsrk --lean --target=native64 > verify.log
grep "LEAN " verify.log
"$LASER" build syntax.lsrk --release --lean --target=native64 --emit-abi "$K_ABI" --static-lib "$here/libsyntax.a" > native.log
if [[ $# == 1 ]]; then
    link_driver bench
    ./bench
    link_driver bench --cfg trace
    ./bench
    exit 0
fi
link_driver compare
./compare | tee compare.log
source "$src/oracle/adapter/test.sh"
"$LASER" build syntax.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_known_unit_static --wasm-export laser_cs_scan_raw --wasm-export laser_cs_lex | tee wasm.log
node "$src/oracle/wasm.js" | tee -a wasm.log
cmp compiler-pin "$KPORT/compiler-pin"
cmp exact3-pin "$KPORT/exact3-pin"
python3 "$src/oracle/evidence.py"
