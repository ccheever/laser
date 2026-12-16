#!/usr/bin/env bash
set -euo pipefail
group=$(cd "$(dirname "$0")" && pwd)
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd)
export TMPDIR=$CARGO_TARGET_DIR CARGO_PROFILE_RELEASE_LTO=false PYTHONDONTWRITEBYTECODE=1
here=$(mktemp -d "$TMPDIR/inline.XXXXXXXX")
export group here CARGO_TARGET_DIR LASER_CACHE_DIR
unset run
echo "$here"
python3 "$group/oracle/base.py"
if [[ ${1:-} != build ]]; then
  : "${RUST_TREE:?}" "${EXACT3_PIN:?}" "${K_PIN:?}"
  RUST_TREE=$(cd "$RUST_TREE" && pwd)
fi
cd "$here"
python3 "$group/../oracle/join.py" . lex tree members walk scope normalize substitute inline
"$LASER" verify graph.lsrk --lean >graph.log
grep 'LEAN CHECKED' graph.log
source "$group/oracle/join.sh"
"$LASER" verify lib.lsrk --lean >verify.log
"$LASER" build lib.lsrk --release --lean --target=native64 --emit-abi "$here/abi" --static-lib "$here/libinline.a" >native.log
"$LASER" build lib.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_lifted --wasm-export laser_cs_hoisted --wasm-export laser_cs_in_query -o lib.wasm >wasm.log
if [[ ${1:-} == build ]]; then
  "$LASER" build graph.lsrk --release --lean --target=native64 --emit-abi "$here/graph_abi" --static-lib "$here/libgraph.a" >graph.native.log
  "$LASER" build graph.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_in_apply --wasm-export laser_cs_in_publish -o graph.wasm >graph.wasm.log
  exit
fi
rustc --edition 2024 --crate-name inline_ffi --crate-type rlib abi/lib.rs -O -L "$here" -l static=inline -o libinline_ffi.rlib
export mode=${1:-check}
python3 "$group/oracle/stock.py"
if [[ $mode == bench ]]; then
  echo pair,rust_ns,k_ns,bytes
  ./bench
  exit
fi
cmp names.txt "$group/oracle/names.txt"
python3 "$group/oracle/replay.py" >vectors.lsrk
cmp hashes.txt "$group/oracle/hashes.txt"
node "$group/oracle/wasm.js" >wasm.count
cat lib.lsrk vectors.lsrk >cases.lsrk
"$LASER" test cases.lsrk --pilot-fuel 200000000 --json >parity.json
source "$group/oracle/adapter/bridge.sh"
source "$group/oracle/adapter/run.sh"
python3 "$group/oracle/evidence.py"
python3 "$group/oracle/sweep.py"
