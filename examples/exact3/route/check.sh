#!/bin/bash
set -euo pipefail
export PYTHONOPTIMIZE=0
if [[ $# -gt 1 || ( $# -eq 1 && "$1" != bench ) ]]; then
    echo "usage: bash check.sh [bench]" >&2
    exit 1
fi
source "$(dirname "$0")/oracle/env.sh"
mkdir -p "$S"
python3 ../base/refresh.py vendor/base
pin="${K_PIN:-${LASER_PIN:-}}"
if [[ -z "$pin" ]]; then
    pin=$(cat "${COMPILER_PIN_FILE:-${KPORT:?set K_PIN, COMPILER_PIN_FILE or KPORT}/compiler-pin}")
fi
rustc --version | tee "$S/rustc.log"
printf '%s\n' "$pin" > "$S/route-pin"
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
bash oracle/grammar.sh | tee "$S/grammar.log"
bash oracle/guards.sh | tee "$S/guards.log"
node oracle/wasm.js | tee "$S/wasm-run.log"
bash oracle/forced.sh | tee "$S/asan.log"
bash oracle/hinge.sh | tee "$S/hinge.log"
python3 oracle/replay.py 0 1 2 44 88 109 122 129 146 154 160 162 1668 1891 1905 5142 4847 4973 1944 1842 2023 1701 1702 1703 1961 4842 4958 5248 5249 4936 5609 5610 5611 5612 5613 5614 5615 5616 5617 5618 5619 5620 5621 5622 | tee "$S/sample.log"
python3 oracle/km-report.py | tee "$S/km-verified.log"
echo 'Verified recorded route and shared mutations against compiler and source hashes'
bash oracle/shared.sh --verified | tee "$S/shared.log"
python3 oracle/pieces.py
bash oracle/packed.sh
bash oracle/pilot.sh
cp oracle/sweeps/named.txt "$S/mutations.log"
tail -1 "$S/mutations.log"
bash oracle/adapter/run.sh > "$S/integrate.log" 2>&1 || { cat "$S/integrate.log"; exit 1; }
grep 'test result:' "$S/integrate.log"
[[ "$pin" == "$(cat "$S/route-pin")" ]]
bash oracle/columns.sh | tee "$S/columns.log"
bash oracle/column-guards.sh | tee "$S/column-guards.log"
python3 oracle/column-report.py | tee "$S/columns-km.log"
python3 oracle/evidence.py
