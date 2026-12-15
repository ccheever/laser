#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
src=$(cd "$(dirname "$0")" && pwd)
crate=$(basename "$src")
mkdir -p "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
export work="$CARGO_TARGET_DIR/port-$crate"
export LC_ALL=C
export TMPDIR="$work/tmp"
mkdir -p "$TMPDIR"
export PIN=${COMPILER_PIN:-}
if [[ -n ${KPORT:-} ]]; then PIN=$(cat "$KPORT/compiler-pin"); fi
if [[ -z $PIN ]]; then PIN="sha256-$(sha256sum "$LASER" | cut -d' ' -f1)"; fi
export PATH="$work:$PATH"
if command -v rustc >/dev/null; then
  export PATH="$work:$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld:$PATH"
fi
if command -v wasm-ld >/dev/null; then
  ln -sf "$(command -v wasm-ld)" "$work/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
fi
k="$work/$crate.lsrk"
python3 "$src/oracle/join.py" "$crate" "$src" "$work" library
if [[ ${1:-} == build ]]; then
  "$LASER" build "$k" --release --lean --target=native64 --static-lib "$work/lib$crate.a"
  "$LASER" build "$k" --release --lean --target=wasm32 --wasm-ld-arg -z --wasm-ld-arg stack-size=1048576 -o "$work/$crate.wasm"
  exit
fi
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
export RUST_TREE=$(cd "${RUST_TREE:?set RUST_TREE to the pinned Exact3 checkout}" && pwd)
cd "$RUST_TREE"
export DEPENDENT=exact-canvas-painter-dash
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
if [[ ${1:-} != bench ]]; then
export BAD_CASES="$work/bad_cases.rs"
export FONTS="$work/fonts.rs"
export PATHS="$work/paths.rs"
export OUTLINE="$work/outline.rs"
printf '#[path="%s/canvas/src/outline.rs"] mod outline;\n' "$PWD" > "$OUTLINE"
export CASES="$work/inputs.rs" CARGO_MANIFEST_DIR="$PWD/$crate"
python3 "$src/oracle/prepare.py" "$CASES"
rustc --edition 2021 -A dead_code -C opt-level=2 -C panic=abort -C lto=fat "${deps[@]}" "$src/oracle/vectors.rs" -o "$work/harvest"
"$work/harvest" > "$work/vectors.tsv"
if [[ ${1:-} == harvest ]]; then exit; fi
gzip -dc "$src/oracle/vectors.tsv.gz" | cmp - "$work/vectors.tsv"
python3 "$src/oracle/join.py" "$crate" "$src" "$work"
k="$work/$crate.lsrk"
"$LASER" test "$k" --target=native64 2>&1 | tee "$work/test.log"
for target in native64 wasm32; do
  "$LASER" verify "$k" --target=$target --lean --json > "$work/$target.json"
  python3 -c 'import json,sys; j=json.load(open(sys.argv[1]));print(sys.argv[1],j["lean_approved_sites"],j["lean_total_sites"])' "$work/$target.json"
done
"$LASER" build "$k" --release --lean --target=wasm32 --wasm-ld-arg -z --wasm-ld-arg stack-size=1048576 -o "$work/test.wasm"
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
    "$(type -P time)" -f "$mode peak RSS %M KiB" "$work/check" "$mode"
  done
  exit
fi
"$work/check" | tee "$work/diff.log"
source "$src/oracle/adapter/run.sh"
python3 "$src/oracle/evidence.py" "$src" "$work"
