#!/usr/bin/env bash
set -euo pipefail
group=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/walk"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
here=$(mktemp -d "$TMPDIR/run.XXXXXXXX")
cd "$here"
echo "$here"
source "$group/oracle/join.sh"
"$LASER" verify walk.lsrk --lean --target=native64 > verify.log
grep "LEAN " verify.log
"$LASER" build walk.lsrk --release --lean --target=native64 --emit-abi "$here/abi" --static-lib "$here/libwalk.a" >native.log
"$LASER" build walk.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_walk_collect --wasm-export laser_cs_step_span --wasm-export laser_cs_visit_spans --wasm-export laser_cs_span_request --wasm-export laser_cs_spans_commit >wasm.log
if [[ ${1:-} == build ]]; then exit 0; fi
: "${RUST_TREE:?}"
(cd "$RUST_TREE" && cargo build --offline --locked --release -p contract-syntax)
driver() {
  local name=$1
  shift
  local deps=()
  for d in "$CARGO_TARGET_DIR"/release/{deps,build/*/*/out}; do
    if [[ -d "$d" ]]; then deps+=(-L "dependency=$d"); fi
  done
  rustc --edition 2024 -O -C panic=abort "$group/oracle/$name.rs" "${deps[@]}" \
    --extern "contract_syntax=$CARGO_TARGET_DIR/release/libcontract_syntax.rlib" "$@" -o "$here/$name"
}
python3 "$group/oracle/inputs.py"
python3 -B "$group/oracle/adapter/project.py"
export WALK_LOANS="$here/loans.rs"
if [[ ${1:-} == bench ]]; then
  source "$group/oracle/bench.sh"
  exit
fi
driver vectors -C opt-level=0
./vectors | sed 's/ $//' >vectors.txt
cmp vectors.txt "$group/oracle/vectors.txt"
python3 "$group/oracle/replay.py" >vectors.lsrk
python3 -B "$group/oracle/adapter/locations.py"
export WALK_LOCATIONS="$here/locations.rs"
driver locations -C opt-level=0
./locations | sed 's/ $//' >locations.txt
cmp locations.txt "$group/oracle/locations.txt"
python3 -B "$group/oracle/locations.py" >locations.lsrk
node "$group/oracle/wasm.js" | tee wasm.result
driver binds -C opt-level=0
./binds >binds.txt
cmp binds.txt "$group/oracle/binds.txt"
python3 "$group/oracle/binds.py" >binds.lsrk
cat walk.lsrk binds.lsrk "$group/tests.lsrk" "$group/oracle/replay.lsrk" vectors.lsrk "$group/oracle/locations.lsrk" locations.lsrk "$group/oracle/span_tests.lsrk" >cases.lsrk
"$LASER" test cases.lsrk | tee parity.log
python3 -B "$group/oracle/seeds.py" | tee seeds.log
source "$group/oracle/adapter/run.sh"
python3 "$group/oracle/evidence.py"
