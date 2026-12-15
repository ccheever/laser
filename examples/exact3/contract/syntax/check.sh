#!/usr/bin/env bash
set -euo pipefail
source "$LANE_ROOT/lane-env.sh"
export TMPDIR="$LANE_ROOT/scratch"
src="$LANE_ROOT/laser/examples/exact3/contract/syntax"
here=$(mktemp -d "$TMPDIR/syntax.XXXXXXXX")
echo "$here"
cd "$LANE_ROOT/rust"
cargo build --offline --locked --release -p contract-syntax
cd "$here"
source "$src/oracle/compile.sh"
if [[ $# == 0 ]]; then
    python3 "$src/oracle/harvest.py" setup
    export CS_CAPTURE="$here/harvest.bin"
    (cd work && cargo test --offline --locked -p contract-syntax) > harvest.log 2>&1 || { tail -60 harvest.log; exit 1; }
    python3 "$src/oracle/harvest.py" collect | tee harvest.txt
    compile_driver vectors
    ./vectors | tee vectors.txt
fi
cat "$src"/vendor/base/{text,number}.lsrk "$src"/shared.lsrk "$src"/lex/{grammar_table,text,lib,lex_raw,literals,rows,cook,lexer,queries}.lsrk | expand -i -t 2 > syntax.lsrk
export K_ABI="$here/abi"
link_driver() {
    compile_driver "$@" -L "$here" -l static=syntax
}
"$LASER" verify syntax.lsrk --lean --target=native64 > verify.log
grep "LEAN " verify.log
"$LASER" build syntax.lsrk --release --lean --target=native64 --emit-abi "$K_ABI" --static-lib "$here/libsyntax.a" > native.log
if [[ $# == 1 && "$1" == bench ]]; then
    link_driver bench
    ./bench
    link_driver bench --cfg trace
    ./bench
    exit 0
fi
python3 "$src/oracle/replay.py" | tee pilot.txt
cat syntax.lsrk "$src/lex/tests.lsrk" "$src/oracle/replay.lsrk" replay_data.lsrk > cases.lsrk
"$LASER" test cases.lsrk 2>&1 | tee parity.log
link_driver compare
./compare | tee compare.log
"$LASER" build syntax.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_known_unit_static --wasm-export laser_cs_scan_raw --wasm-export laser_cs_lex | tee wasm.log
node "$src/oracle/wasm.js" | tee -a wasm.log
