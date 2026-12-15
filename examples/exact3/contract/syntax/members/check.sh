#!/usr/bin/env bash
set -euo pipefail
src=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$LASER_CACHE_DIR" "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
export LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd)
export TMPDIR="$CARGO_TARGET_DIR/members"
mkdir -p "$TMPDIR"
here=$(mktemp -d "$TMPDIR/run.XXXXXXXX")
echo "$here"
cd "$here"
python3 "$src/../oracle/join.py" . lex members
"$LASER" verify joined.lsrk --target=native64 --lean > verify.log
grep 'LEAN ' verify.log
"$LASER" build joined.lsrk --release --lean --target=native64 --emit-abi "$here/abi" --static-lib "$here/libmembers.a" > native.log
"$LASER" build joined.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_tool_derive -o members.wasm > wasm.log
if [[ ${1:-} == build ]]; then exit 0; fi
: "${RUST_TREE:?}"
(cd "$RUST_TREE" && cargo build --offline --locked --release -p contract-syntax)
source "$src/../oracle/compile.sh"
source "$src/oracle/link.sh"
compile_driver vectors
./vectors > answers.tsv
cmp answers.tsv "$src/oracle/vectors.tsv"
python3 "$src/oracle/replay.py" answers.tsv > replay.lsrk
cat joined.lsrk "$src/tests.lsrk" replay.lsrk > cases.lsrk
"$LASER" test cases.lsrk 2>&1 | tee parity.log
python3 "$src/oracle/evidence.py"
