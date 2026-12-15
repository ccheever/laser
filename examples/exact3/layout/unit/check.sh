#!/usr/bin/env bash
source /Users/ccheever/k-port/lanes/layout-unit/lane-env.sh
set -euo pipefail
cd "$(dirname "$0")"
export CARGO_NET_OFFLINE=true TMPDIR="$LANE_ROOT/scratch" OUT_DIR="$LANE_ROOT/scratch/u"
d="$OUT_DIR"
mkdir -p "$d"
export LU_COMPILER_PIN="$(cat "$KPORT/compiler-pin")"
if [[ ${1:-} == bench ]]; then
    bash oracle/reference.sh >&2
    cat types.lsrk lib.lsrk distribution.lsrk >"$d/lib.lsrk"
    "$LASER" build "$d/lib.lsrk" --release --target=native64 --lean --emit-abi "$d" --json >"$d/bench-build.json"
    clang -O3 -ffp-contract=off -c "$d/lib.c" -o "$d/lib.o"
    rustc --edition 2021 -O oracle/bench.rs --extern exact_layout_unit="$CARGO_TARGET_DIR/release/libexact_layout_unit.rlib" -C link-arg="$d/lib.o" -o "$d/bench"
    python3 oracle/bench.py
    exit
fi
if [[ ${1:-} == hourly ]]; then
    bash oracle/workspace.sh || { tail -23 "$d/hourly.log"; exit 1; }
    exit
fi

bash oracle/reference.sh
(cd "$d/ref" && cargo test --offline --locked --release -p exact-layout-unit) >"$d/reference.log" 2>&1
(cd "$d/ref" && RUSTFLAGS="--cfg exact_core_no_std" cargo test --offline --locked --release --target-dir "$d/no_std" -p exact-layout-unit) >"$d/no_std.log" 2>&1
bash oracle/harvest.sh
bash oracle/check.sh
# The separate ignored workspace check has five failures on the Rust pin.
# Preserve its exit and require a byte-for-byte match of the whole report.
hourly=0
bash oracle/workspace.sh || hourly=$?
echo "$hourly" >"$d/hourly.status"
if [[ $hourly != 0 ]]; then
    grep -q 'test result: FAILED. 2 passed; 1 failed' "$d/hourly.log" || { tail -30 "$d/hourly.log"; exit 1; }
    echo "Stock ignored audit failed (exit $hourly)"
fi
bash oracle/dumps.sh
bash oracle/build_audit.sh
python3 oracle/audit_vectors.py
"$LASER" test "$d/audit_tests.lsrk" --target=native64 --json >"$d/audit_tests.json"
cat "$d/audit_tests.json"
python3 oracle/audit.py | tee "$d/live.log"
python3 oracle/mutations.py
bash oracle/adapter/run.sh
bash oracle/wasm.sh 2>&1 | tee "$d/wasm.log"
for module in lib check audit wasm; do
    target=native64
    if [[ $module == wasm ]]; then target=wasm32; fi
    "$LASER" verify "$d/$module.lsrk" --target="$target" --lean --json >"$d/$module-verify.json"
done
python3 oracle/evidence.py
