#!/bin/bash
source "$LANE_ROOT/lane-env.sh"
set -euo pipefail
cd "$LANE_ROOT/laser/examples/exact3/route"
source oracle/env.sh
mkdir -p "$S"
cp "$KPORT/compiler-pin" "$S/route-pin"
(cd "$R" && cargo test --offline --locked --release -p exact-route -- --test-threads=3) > "$S/rust-release.log" 2>&1 || { cat "$S/rust-release.log"; exit 1; }
grep 'test result:' "$S/rust-release.log"
bash oracle/reference.sh
HARVEST_ONLY=1 python3 oracle/compare.py | tee "$S/harvest.log"
bash oracle/build.sh
if [[ "${1:-}" = bench ]]; then
    bash oracle/bench.sh | tee "$S/benchmark.log"
    exit 0
fi
python3 oracle/compare.py | tee "$S/compare.log"
node oracle/wasm.js | tee "$S/wasm-run.log"
bash oracle/forced.sh | tee "$S/asan.log"
bash oracle/hinge.sh | tee "$S/hinge.log"
result=0
python3 oracle/replay.py all > "$S/fullfail.log" 2>&1 || result=$?
cat "$S/fullfail.log"
if [[ $result != 0 ]]; then
    grep -Fq '[LSR0102] FixedArray[T, N] requires positive integer length N <= 1048576' "$S/fullfail.log" || exit "$result"
    result=2
fi
python3 oracle/replay.py 0 1 2 44 88 109 122 129 146 154 160 162 1668 1891 1905 5142 4847 4973 1944 1842 2023 1701 1702 1703 1961 4842 4958 5248 5249 4936 | tee "$S/sample.log"
python3 oracle/mutate.py | tee "$S/mutations.log"
bash oracle/adapter/run.sh > "$S/integrate.log" 2>&1 || { cat "$S/integrate.log"; exit 1; }
grep 'test result:' "$S/integrate.log"
cmp "$KPORT/compiler-pin" "$S/route-pin"
python3 oracle/evidence.py
exit "$result"
