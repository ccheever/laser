#!/usr/bin/env bash
set -euo pipefail
group=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd)
if [[ ${1:-} != build ]]; then
  : "${RUST_TREE:?point RUST_TREE at the pinned Exact3 checkout}"
  RUST_TREE=$(cd "$RUST_TREE" && pwd)
fi
export TMPDIR="$CARGO_TARGET_DIR/walk"
mkdir -p "$TMPDIR"
here=$(mktemp -d "$TMPDIR/run.XXXXXXXX")
cd "$here"
echo "$here"
if [[ ${1:-} == build ]]; then
  :
elif [[ -n ${KPORT:-} && -f $KPORT/compiler-pin ]]; then
  cp "$KPORT/compiler-pin" compiler-pin
  cp "$KPORT/exact3-pin" exact3-pin
else
  printf '%s\n' "${K_PIN:?}" >compiler-pin
  printf '%s\n' "${EXACT3_PIN:?}" >exact3-pin
fi
source "$group/oracle/join.sh"
"$LASER" verify walk.lsrk --lean --target=native64 > verify.log
grep "LEAN " verify.log
"$LASER" build walk.lsrk --release --lean --target=native64 --emit-abi "$here/abi" --static-lib "$here/libwalk.a" >native.log
"$LASER" build walk.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_walk_collect --wasm-export laser_cs_step_span --wasm-export laser_cs_visit_spans --wasm-export laser_cs_span_request --wasm-export laser_cs_spans_commit >wasm.log
if [[ ${1:-} != bench ]]; then source "$group/oracle/aggregate.sh"; fi
if [[ ${1:-} == build ]]; then exit 0; fi
(cd "$RUST_TREE" && cargo build --offline --locked --release -p contract-syntax --message-format=json) >artifacts.json
python3 - <<'ARTIFACTS'
import json
from pathlib import Path
libs = [Path(f) for line in open("artifacts.json") for f in json.loads(line).get("filenames", []) if f.endswith(".rlib")]
syntax, = [p for p in libs if p.name.startswith("libcontract_syntax")]
Path("syntax.path").write_text(str(syntax))
Path("deps.txt").write_text("".join(str(p)+"\n" for p in sorted({p.parent for p in libs})))
ARTIFACTS
driver() {
  local name=$1
  shift
  local deps=()
  while IFS= read -r d; do deps+=(-L "dependency=$d"); done <deps.txt
  rustc --edition 2024 -O -C panic=abort "$group/oracle/$name.rs" "${deps[@]}" \
    --extern "contract_syntax=$(cat syntax.path)" "$@" -o "$here/$name"
}
python3 "$group/oracle/inputs.py"
python3 -B "$group/oracle/adapter/project.py"
export WALK_LOANS="$here/loans.rs"
if [[ ${1:-} == bench ]]; then
  source "$group/oracle/bench.sh"
  exit
fi
python3 -B "$group/oracle/adapter/locations.py"
export WALK_LOCATIONS="$here/locations.rs"
rustc --edition 2024 --crate-name walk_ffi --crate-type rlib "$here/abi/walk.rs" -O -L "$here" -l static=walk -o "$here/libwalk_ffi.rlib"
driver driver -C opt-level=1 --cfg reference --extern "walk_ffi=$here/libwalk_ffi.rlib" -L "$here"
./driver vectors | sed 's/ $//' >vectors.txt
cmp vectors.txt "$group/oracle/vectors.txt"
python3 "$group/oracle/replay.py" >vectors.lsrk
./driver locations | sed 's/ $//' >locations.txt
cmp locations.txt "$group/oracle/locations.txt"
python3 -B "$group/oracle/locations.py" >locations.lsrk
node "$group/oracle/wasm.js" | tee wasm.result
./driver binds >binds.txt
cmp binds.txt "$group/oracle/binds.txt"
python3 "$group/oracle/binds.py" >binds.lsrk
cat walk.lsrk binds.lsrk "$group/tests.lsrk" "$group/oracle/replay.lsrk" vectors.lsrk "$group/oracle/locations.lsrk" locations.lsrk "$group/oracle/span_tests.lsrk" >cases.lsrk
"$LASER" test cases.lsrk | tee parity.log
python3 -B "$group/oracle/seeds.py" | tee seeds.log
source "$group/oracle/harvest.sh"
./driver corpus | tee corpus.log
source "$group/oracle/adapter/run.sh"
python3 "$group/oracle/evidence.py"
