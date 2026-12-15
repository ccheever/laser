#!/usr/bin/env bash
set -euo pipefail
g=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
src=$(cd "$g/.." && pwd)
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export TMPDIR=$(cd "$CARGO_TARGET_DIR" && pwd)
here=$(mktemp -d "$TMPDIR/cs_expr.XXXXXXXX")
cd "$here"
echo "$here"
if [[ ${1:-} == mutate ]]; then source "$g/oracle/sweep.sh"; fi
python3 "$src/oracle/join.py" . lex tree members cursor expr
"$LASER" verify joined.lsrk --lean --target=native64 >verify.log || { tail -30 verify.log; exit 1; }
"$LASER" build joined.lsrk --release --lean --target=native64 --emit-abi "$here/abi" --static-lib "$here/libjoined.a" > native.log
"$LASER" build joined.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_lex --wasm-export laser_cs_ex_look --wasm-export laser_cs_ex_parse --wasm-export laser_cs_ex_expand --wasm-export laser_cs_ex_next --wasm-export laser_cs_p_canonical_html_tag --wasm-export laser_cs_ex_bound > wasm.log
if [[ ${1:-} == build ]]; then exit 0; fi
: "${RUST_TREE:?}"
(cd "$RUST_TREE" && cargo build --offline --locked --release -p contract-syntax)
source "$src/oracle/compile.sh"
source "$g/oracle/prepare.sh"
source "$g/oracle/bind.sh"
rustc --edition 2024 -O -C panic=abort "$g/oracle/vectors.rs" "${deps[@]}" --extern "contract_syntax=$CARGO_TARGET_DIR/release/libcontract_syntax.rlib" --extern capture=libcapture.rlib -o vectors
python3 "$g/oracle/inputs.py" | ./vectors >vectors.txt
python3 "$g/oracle/replay.py"
cat joined.lsrk "$g/oracle/replay.lsrk" "$g/oracle/grammar.lsrk" "$g/oracle/surface.lsrk" cases.lsrk > tests.lsrk
"$LASER" test tests.lsrk 2>&1 | tee parity.log
cmp "$g/oracle/vectors.txt" vectors.txt
cmp "$g/oracle/grammar.out" grammar.out
cmp "$g/oracle/surface.out" surface.out
node "$g/oracle/wasm.js" | tee -a wasm.log
python3 "$g/oracle/mutate.py" | tee negative.log
source "$g/oracle/adapter/run.sh"
python3 "$g/oracle/evidence.py"
