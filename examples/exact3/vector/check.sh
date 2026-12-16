#!/usr/bin/env bash
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false
src=$(cd "$(dirname "$0")" && pwd)
crate=$(basename "$src")
mkdir -p "$CARGO_TARGET_DIR"
export CARGO_TARGET_DIR=$(cd "$CARGO_TARGET_DIR" && pwd)
export work="$CARGO_TARGET_DIR/port-$crate"
export LC_ALL=C
export TMPDIR="$work/tmp"
mkdir -p "$TMPDIR"
export PIN=${K_PIN:-${LASER_PIN:-}}
export PATH="$work:$PATH"
if command -v rustc >/dev/null; then
  export PATH="$work:$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld:$PATH"
fi
if command -v wasm-ld >/dev/null; then
  ln -sf "$(command -v wasm-ld)" "$work/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
fi
k="$work/$crate.lsrk"
python3 "$src/oracle/snapshot.py"
python3 "$src/oracle/join.py" "$crate" "$src" "$work" library
if [[ ${1:-} == build ]]; then
  "$LASER" build "$k" --release --lean --target=native64 --static-lib "$work/lib$crate.a"
  "$LASER" build "$k" --release --lean --target=wasm32 --wasm-ld-arg -z --wasm-ld-arg stack-size=1048576 -o "$work/$crate.wasm"
  exit
fi
: "${PIN:?export K_PIN or LASER_PIN with the compiler commit}"
export RUST_TREE=${RUST_TREE:-${EXACT3_BASE:-}}
RUST_TREE=$(cd "${RUST_TREE:?set RUST_TREE or EXACT3_BASE to the pinned checkout}" && pwd)
export EXACT3_PIN=${EXACT3_PIN:-$(git -C "$RUST_TREE" rev-parse HEAD)}
: "${EXACT3_PIN:?set EXACT3_PIN when using an archive}"
cd "$RUST_TREE"
if [[ ${1:-} != bench ]]; then
  python3 "$src/oracle/workspace.py" reference "$crate"
  cd "$work/reference"
  : > "$work/math.log"
fi
export DEPENDENT=exact-sdui-host
cargo build --offline --locked --release -p "exact-$crate" --message-format=json > "$work/cargo.jsonl"
python3 "$src/oracle/deps.py" "$work/cargo.jsonl" "exact_$crate" > "$work/deps"
deps=()
while IFS= read -r arg; do deps+=("$arg"); done < "$work/deps"
if [[ ${1:-} != bench ]]; then
export SEEDS="$work/seeds.rs"
export LOWER="$work/lower.rs"
deps+=(--cfg grammar_test --extern "$(python3 "$src/oracle/deps.py" "$work/cargo.jsonl" exact_svg_parse | tail -1)")
export CONSTANT="$work/constant.rs"
export PORT_LINE="$src/oracle/line.rs" PORT_LINE_ORIGINAL="$work/line.txt"
export SHAPES="$work/shapes.rs"
export CASES="$work/inputs.rs" CARGO_MANIFEST_DIR="$PWD/$crate"
python3 "$src/oracle/prepare.py" "$CASES"
rustc --edition 2021 -A dead_code -C opt-level=2 -C panic=abort "${deps[@]}" "$src/oracle/vectors.rs" -o "$work/harvest"
python3 "$src/oracle/capture.py" harvest > "$work/vectors.tsv"
source "$src/oracle/plans.sh"
cd "$RUST_TREE"
export CARGO_MANIFEST_DIR="$RUST_TREE/vector"
source "$src/oracle/boundaries.sh"
cd "$RUST_TREE"
if [[ ${1:-} == harvest ]]; then exit; fi
gzip -dc "$src/oracle/vectors.tsv.gz" | cmp - "$work/vectors.tsv"
python3 "$src/oracle/join.py" "$crate" "$src" "$work"
k="$work/$crate.lsrk"
python3 "$src/oracle/snapshot.py"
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
rustc --edition 2021 -C opt-level=3 -C panic=abort "${deps[@]}" -L "$abi" -l static=port "$src/oracle/check.rs" -o "$work/check"
if [[ ${1:-} == bench ]]; then
  echo "Validate one dashed vector path"
  for mode in rust k; do
    python3 - "$work/check" "$mode" <<'PYTIME'
import resource, subprocess, sys
subprocess.run(sys.argv[1:], check=True)
rss = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
print(sys.argv[2], "peak RSS", rss // 1024 if sys.platform == 'darwin' else rss, "KiB")
PYTIME
  done
  exit
fi
python3 "$src/oracle/capture.py" check | tee "$work/diff.log"
"$work/check" probe > "$work/probe.txt"
source "$src/oracle/adapter/run.sh"
python3 "$src/oracle/sweep_hash.py" verify | tee "$work/sweep.log"
python3 "$src/oracle/evidence.py" "$src" "$work"
