#!/bin/bash
source /home/ccheever/k-port/lanes/canvas-vector/lane-env.sh
set -eu
crate=$(basename "$PWD")
src="$PWD"
export TMPDIR="$LANE_ROOT/scratch"
work="$TMPDIR/$crate"
mkdir -p "$work"
cd "$LANE_ROOT/rust"
export PATH="$work:$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/gcc-ld:$PATH"
ln -sf "$(command -v wasm-ld)" "$work/wasm-ld-$(clang -dumpversion | cut -d. -f1)"
cat "$src"/*.lsrk > "$work/$crate.lsrk"
k="$work/$crate.lsrk"
"$LASER" test "$k" --target=native64
for target in native64 wasm32; do
  "$LASER" verify "$k" --target=$target --lean --json > "$work/$target.json"
  python3 -c 'import json,sys; j=json.load(open(sys.argv[1]));print(sys.argv[1],j["lean_approved_sites"],j["lean_total_sites"])' "$work/$target.json"
done
"$LASER" build "$k" --release --lean --target=wasm32 -o "$work/test.wasm"
node - "$work/test.wasm" <<'JS'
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
abi=$(mktemp -d "$work/abi.XXXXXX")
"$LASER" build "$k" --release --lean --target=native64 --emit-abi "$abi" --static-lib "$abi/libport.a" > "$work/build.log"
export BINDINGS="$abi/$crate.rs"
deps=()
for dir in "$CARGO_TARGET_DIR"/release/build/*/*/out "$CARGO_TARGET_DIR/release/deps"; do deps+=(-L "dependency=$dir"); done
rlib=$(find "$CARGO_TARGET_DIR/release" -name "libexact_${crate}-*.rlib" -print -quit)
rustc --edition 2021 -C opt-level=3 -C lto=fat "${deps[@]}" --extern "exact_$crate=$rlib" -L "$abi" -l static=port "$src/oracle/check.rs" -o "$work/check"
"$work/check"
