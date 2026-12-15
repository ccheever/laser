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
python3 "$src/oracle/join.py" . lex cursor expr
if [[ ${1:-} != replay ]]; then
    "$LASER" verify joined.lsrk --lean --target=native64 >verify.log || { tail -30 verify.log; exit 1; }
    "$LASER" build joined.lsrk --release --lean --target=native64 --emit-abi "$here/abi" --static-lib "$here/libjoined.a" > native.log
    "$LASER" build joined.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_ex_look > wasm.log
if [[ ${1:-} == build ]]; then exit 0; fi
: "${RUST_TREE:?}"
(cd "$RUST_TREE" && cargo build --offline --locked --release -p contract-syntax)
source "$src/oracle/compile.sh"
cp -R "$RUST_TREE/contract/syntax/src" lib
cat "$g/oracle/expose.rs" >>lib/parser.rs
cp "$g/oracle/adapter/pack.rs" lib/parser/
motion=$(find "$CARGO_TARGET_DIR/release" -name 'libexact_motion-*.rlib' | sort | head -1)
rustc --edition 2024 -O -C panic=abort --crate-name capture --crate-type rlib lib/lib.rs --extern "exact_motion=$motion" "${deps[@]}" -o libcapture.rlib
source "$g/oracle/bind.sh"
rustc --edition 2024 -O -C panic=abort "$g/oracle/vectors.rs" "${deps[@]}" --extern "contract_syntax=$CARGO_TARGET_DIR/release/libcontract_syntax.rlib" --extern capture=libcapture.rlib -o vectors
python3 "$g/oracle/inputs.py" | ./vectors >vectors.txt
python3 "$g/oracle/replay.py"
cat joined.lsrk "$g/oracle/replay.lsrk" cases.lsrk > tests.lsrk
"$LASER" test tests.lsrk 2>&1 | tee parity.log
cmp "$g/oracle/vectors.txt" vectors.txt
node "$g/oracle/wasm.js" | tee -a wasm.log
python3 "$g/oracle/mutate.py" | tee negative.log
python3 "$g/oracle/evidence.py"
