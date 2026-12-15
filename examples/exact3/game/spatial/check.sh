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
source oracle/examples.sh
source oracle/large.sh
bash -eu -o pipefail oracle/fallback.sh
bash -eu -o pipefail oracle/runs.sh
bash -eu -o pipefail oracle/run_native.sh
bash -eu -o pipefail oracle/run_mutate.sh
python3 oracle/replay.py "$dir/vectors" queries >"$dir/vectors.lsrk"
cat oracle/graph.lsrk >"$dir/graph-test.lsrk"
python3 oracle/replay.py "$dir/vectors" graph >>"$dir/graph-test.lsrk"
# Split disjoint worlds between two workers. Two more replay the script.
for part in 0 1; do
  cat "$src" oracle/replay.lsrk >"$dir/group$part.lsrk"
  if [[ $part == 0 ]]; then cat "$dir/graph-test.lsrk" >>"$dir/group$part.lsrk"; fi
  awk -v part="$part" 'int((NR-1)/3)%2 == part' "$dir/vectors.lsrk" >>"$dir/group$part.lsrk"
  "$LASER" test "$dir/group$part.lsrk" --target=native64 >"$dir/group$part.log" 2>&1 &
  workers[$part]=$!
done
bash -eu -o pipefail oracle/digest.sh &
workers[2]=$!
failed=0
for pid in "${workers[@]}"; do wait "$pid" || failed=1; done
cat "$dir/group0.log" "$dir/group1.log" | tee "$dir/replay.log"
if [[ $failed != 0 ]]; then exit 1; fi
bash -eu -o pipefail oracle/extra.sh &
supplement=$!
status=0
bash -eu -o pipefail oracle/portable.sh && bash -eu -o pipefail oracle/mutations.sh || status=1
wait "$supplement" || status=1
if [[ $status != 0 ]]; then exit 1; fi
bash -eu -o pipefail oracle/integrate.sh 2>&1 | tee "$dir/integration.log"
python3 oracle/evidence.py "$dir"
