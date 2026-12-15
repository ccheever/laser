rustc --version > "$here/rustc"
cargo build --offline --locked --release -p contract-syntax --message-format=json-render-diagnostics >"$here/release.jsonl"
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
    node "$src/oracle/wasm.js" graph.wasm | tee graph.replay.log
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
export K_ABI="$here/abi"
link_driver() {
    compile_driver "$@" -L "$here" -l static=syntax
}
if [[ $# == 0 ]]; then
    python3 "$src/oracle/replay.py" | tee pilot.txt
    python3 -B "$src/oracle/audit.py" lex --compare
    cat syntax.lsrk "$src/oracle/base_tests.lsrk" "$src/lex/tests.lsrk" query_data.lsrk "$src/oracle/replay.lsrk" replay_data.lsrk "$src/oracle/type_replay.lsrk" type_data.lsrk > cases.lsrk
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
source "$src/oracle/paired.sh"
source "$src/oracle/generate.sh"
"$LASER" build syntax.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_known_unit_static --wasm-export laser_cs_scan_raw --wasm-export laser_cs_lex | tee wasm.log
node "$src/oracle/wasm.js" | tee -a wasm.log
if [[ -n ${KPORT:-} && -f $KPORT/compiler-pin ]]; then
    cmp compiler-pin "$KPORT/compiler-pin"
    cmp exact3-pin "$KPORT/exact3-pin"
fi
# Always run the independent lexer checks, even after a group failure.
# Only publish an aggregate if every component succeeded in this run.
if [[ ${#failed[@]} != 0 ]]; then
    echo "Failed syntax groups: ${failed[*]}. Logs in $here" >&2
    exit 1
fi
python3 -B "$src/oracle/evidence.py"
