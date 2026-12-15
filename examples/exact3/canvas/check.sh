#!/bin/bash
set -euo pipefail
source "${LANE_ROOT:-/home/ccheever/k-port/lanes/canvas-vector}/lane-env.sh"
src=$(cd "$(dirname "$0")" && pwd)
crate=$(basename "$src")
export TMPDIR="$LANE_ROOT/scratch"
work="$TMPDIR/$crate"
mkdir -p "$work"
export PIN=$(cat "$KPORT/compiler-pin")
export DEPENDENT=exact-canvas-painter-dash
cd "$LANE_ROOT/rust"
export PATH="$work:$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/gcc-ld:$PATH"
ln -sf "$(command -v wasm-ld)" "$work/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
cargo build --offline --locked --release -p "exact-$crate" --message-format=json > "$work/cargo.jsonl"
rlib=$(python3 - "$work/cargo.jsonl" "exact_$crate" <<'PY'
import sys,json
for line in open(sys.argv[1]):
 j=json.loads(line)
 if j.get('reason')=='compiler-artifact' and j['target']['name']==sys.argv[2]:
  print(next(p for p in j['filenames'] if p.endswith('.rlib')))
PY
)
deps=()
for dir in "$CARGO_TARGET_DIR"/release/build/*/*/out "$CARGO_TARGET_DIR/release/deps"; do deps+=(-L "dependency=$dir"); done
deps+=(--extern "exact_$crate=$rlib")
k="$work/$crate.lsrk"
if [[ ${1:-} == bench ]]; then
  mkdir -p "$work/bench"
  k="$work/bench/$crate.lsrk"
  LC_ALL=C python3 - "$src" "$k" <<'PYTHON'
from pathlib import Path
import sys
p=Path(sys.argv[1])
Path(sys.argv[2]).write_text('\n'.join(f.read_text() for f in sorted((p/'vendor/base').glob('*.lsrk'))+sorted(p.glob('*.lsrk'))))
PYTHON
else
export BAD_CASES="$work/bad_cases.rs"
export FONTS="$work/fonts.rs"
export OUTLINE="$work/outline.rs"
printf '#[path="%s/canvas/src/outline.rs"] mod outline;\n' "$PWD" > "$OUTLINE"
export CASES="$work/inputs.rs" CARGO_MANIFEST_DIR="$PWD/$crate"
python3 "$src/oracle/prepare.py" "$CASES"
rustc --edition 2021 -A dead_code -C opt-level=2 -C panic=abort -C lto=fat "${deps[@]}" "$src/oracle/vectors.rs" -o "$work/harvest"
"$work/harvest" > "$work/vectors.tsv"
if [[ ${1:-} == harvest ]]; then exit; fi
python3 "$src/oracle/join.py" "$crate" "$src" "$work"
k="$work/$crate.lsrk"
"$LASER" test "$k" --target=native64 2>&1 | tee "$work/test.log"
for target in native64 wasm32; do
  "$LASER" verify "$k" --target=$target --lean --json > "$work/$target.json"
  python3 -c 'import json,sys; j=json.load(open(sys.argv[1]));print(sys.argv[1],j["lean_approved_sites"],j["lean_total_sites"])' "$work/$target.json"
done
"$LASER" build "$k" --release --lean --target=wasm32 -o "$work/test.wasm"
node - "$work/test.wasm" <<'JS' | tee "$work/wasm.log"
const e=new WebAssembly.Instance(new WebAssembly.Module(require("fs").readFileSync(process.argv[2]))).exports
const p=e.memory.grow(1)*65536
let n=0
for(const [name,f] of Object.entries(e))if(name.startsWith("laser_test_")){
  const b=new Uint8Array(e.memory.buffer)
  b[p]=0
  if(f(p)!==0||b[p]!==1)throw Error(name)
  n++
}
if(!n)throw Error("missing tests")
console.log(n,"Wasm tests")
JS
fi
abi=$(mktemp -d "$work/abi.XXXXXX")
"$LASER" build "$k" --release --lean --target=native64 --emit-abi "$abi" --static-lib "$abi/libport.a" > "$work/build.log"
export BINDINGS="$abi/$crate.rs"
rustc --edition 2021 -C opt-level=3 -C panic=abort -C lto=fat "${deps[@]}" -L "$abi" -l static=port "$src/oracle/check.rs" -o "$work/check"
if [[ ${1:-} == bench ]]; then
  echo "Scan a 65-record drawing for text"
  for mode in rust k; do
    /usr/bin/time -f "$mode peak RSS %M KiB" "$work/check" "$mode"
  done
  exit
fi
"$work/check" | tee "$work/diff.log"
bash "$src/oracle/adapter/run.sh" "$abi" "$DEPENDENT"
python3 "$src/oracle/evidence.py" "$src" "$work"
