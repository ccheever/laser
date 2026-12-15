#!/bin/bash
set -euo pipefail
source "$LANE_ROOT/lane-env.sh"
cd "$(dirname "$0")"
export here="$PWD" dir="$LANE_ROOT/scratch/spatial-run"
mkdir -p "$dir/bin"
ln -sf "$(command -v llvm-ar)" "$dir/bin/ar"
export TMPDIR="$dir" PATH="$PWD/oracle:$dir/bin:$PATH" LASER_WASM_CC="$PWD/oracle/clang"
export K_BINDINGS="$dir/abi/spatial.rs"
source oracle/rust.sh >"$dir/harvest.log"
cat "$dir/harvest.log"
src="$dir/spatial.lsrk"
cat $(cat modules) >"$src"
"$LASER" verify "$src" --lean --target=native64 --json >"$dir/verification.json"
"$LASER" build "$src" --lean --release --target=native64 --emit-abi "$dir/abi" --static-lib "$dir/libspatial.a" --json >"$dir/native.json"
driver=main
if [[ ${1:-} == bench ]]; then driver=bench; fi
(cd "$LANE_ROOT/rust/game"; rustc --edition 2021 -O -C overflow-checks=yes "${deps[@]}" "$here/oracle/$driver.rs" -L "native=$dir" -l static=spatial -o "$dir/$driver")
if [[ $driver == bench ]]; then /usr/bin/time -l "$dir/bench"; exit; fi
"$dir/main" "$dir/vectors" | tee "$dir/oracle.log"
python3 oracle/replay.py "$dir/vectors" queries >"$dir/vectors.lsrk"
cat oracle/graph.lsrk >"$dir/graph-test.lsrk"
python3 oracle/replay.py "$dir/vectors" graph >>"$dir/graph-test.lsrk"
cat "$src" oracle/replay.lsrk "$dir/graph-test.lsrk" "$dir/vectors.lsrk" >"$dir/all.lsrk"
"$LASER" test "$dir/all.lsrk" --target=native64 2>&1 | tee "$dir/replay.log"
bash -eu -o pipefail oracle/portable.sh
bash -eu -o pipefail oracle/mutations.sh
bash -eu -o pipefail oracle/integrate.sh 2>&1 | tee "$dir/integration.log"
python3 oracle/evidence.py "$dir"
