#!/usr/bin/env bash
set -euo pipefail
view=$(cd "$(dirname "$BASH_SOURCE")" && pwd)
src=$(cd "$view/.." && pwd)
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$LASER_CACHE_DIR" "$CARGO_TARGET_DIR"
export TMPDIR="$CARGO_TARGET_DIR/contract-syntax-view"
mkdir -p "$TMPDIR"
here=$(mktemp -d "$TMPDIR/run.XXXXXXXX")
cd "$here"
echo "$here"
python3 "$src/oracle/join.py" "$here" lex tree members cursor view
"$LASER" verify joined.lsrk --lean --target=native64 > verify.log
grep "LEAN " verify.log
"$LASER" build joined.lsrk --release --lean --target=native64 --emit-abi "$here/abi" --static-lib "$here/libview.a" > native.log
"$LASER" build joined.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_view_end --wasm-export laser_cs_view_step --wasm-export laser_cs_view_probe > wasm.log
if [[ ${1:-} == build ]]; then exit 0; fi
if [[ ${1:-} == bench ]]; then
  export K_ABI="$here/abi"
  rustc --edition 2024 -O "$view/oracle/bench.rs" -L "$here" -l static=view -o bench
  echo "extent: 112000 lookups per round, elapsed ns and checksum"
  ./bench
  exit 0
fi
: "${RUST_TREE:?}"
rustc --version > rustc
(cd "$RUST_TREE" && cargo build --offline --locked --release -p contract-syntax)
python3 "$src/oracle/harvest.py" setup
export CS_CAPTURE="$here/harvest.bin"
(cd work && cargo test --offline --locked -p contract-syntax) > harvest.log 2>&1 || { tail -50 harvest.log; exit 1; }
unset CS_CAPTURE
python3 "$src/oracle/harvest.py" collect | tee harvest.txt
source "$src/oracle/compile.sh"
src=$view
compile_driver vectors
./vectors > extents.txt
cmp extents.txt "$view/oracle/extents.txt"
python3 "$view/oracle/replay.py" > replay.lsrk
python3 "$view/oracle/focus.py" joined.lsrk "$view/tests.lsrk" replay.lsrk > tests.lsrk
"$LASER" test tests.lsrk | tee parity.log
sed 's/if k<CS_T_NEWLINE: return i/if k<=CS_T_NEWLINE: return i/' tests.lsrk > mutant.lsrk
if "$LASER" test mutant.lsrk > mutant.log 2>&1; then exit 1; fi
grep -q 'FAIL test_cs_view_extent' mutant.log
python3 "$view/oracle/adapter/install.py"
rustc --edition 2024 --crate-name view_ffi --crate-type rlib "$here/abi/joined.rs" -O -L "$here" -l static=view -o "$here/libview_ffi.rlib"
source "$view/oracle/compare.sh"
node "$view/oracle/wasm.js" | tee wasm-test.log
python3 "$view/oracle/focus.py" joined.lsrk "$view/oracle/requests.lsrk" "$view/oracle/guards.lsrk" all.lsrk > requests.lsrk
"$LASER" test requests.lsrk | tee requests.log
source "$view/oracle/adapter/run.sh"
VIEW_WORK="$here/mutations" "$view/oracle/mutate.sh" | tee mutations.log
python3 "$view/oracle/evidence.py"
