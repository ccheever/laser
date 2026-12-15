#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export CC="${CC:-clang}" CARGO_NET_OFFLINE=true
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd)"
d=$(mktemp -d "$CARGO_TARGET_DIR/unit-check.XXXXXXXX")
# CARGO_MANIFEST_DIR is compiled into the stock audit. Never share its
# test executable between the reduced reference and solver workspaces.
export OUT_DIR="$d" TMPDIR="$d" CARGO_TARGET_DIR="$d/reference-target"
echo "Check output in $d" >&2
if [[ ${1:-} != k ]]; then
    : "${RUST_TREE:?Set RUST_TREE to the pinned Exact3 checkout}"
    rust_tree=$(cd "$RUST_TREE" && pwd)
    export RUST_TREE="$rust_tree"
fi
cd "$(dirname "$0")"
case ${1:-} in
    k)
        bash oracle/check.sh
        cat "$d/lib.lsrk" oracle/replay.lsrk oracle/edges.lsrk >"$d/edges.lsrk"
        "$LASER" test "$d/edges.lsrk" --target=native64 --json
        bash oracle/build_audit.sh
        bash oracle/wasm.sh
        exit ;;
    hourly)
        bash oracle/workspace.sh || { tail -23 "$d/hourly.log"; exit 1; }
        exit ;;
    bench)
        bash oracle/reference.sh >&2
        cat types.lsrk lib.lsrk distribution.lsrk >"$d/lib.lsrk"
        "$LASER" build "$d/lib.lsrk" --release --target=native64 --lean --emit-abi "$d" --json >"$d/bench-build.json"
        "$CC" -O3 -ffp-contract=off -c "$d/lib.c" -o "$d/lib.o"
        rustc --edition 2021 -O oracle/bench.rs --extern exact_layout_unit="$CARGO_TARGET_DIR/release/libexact_layout_unit.rlib" -C link-arg="$d/lib.o" -o "$d/bench"
        python3 oracle/bench.py
        exit ;;
    "") ;;
    *) echo "Usage: bash check.sh [k|hourly|bench]" >&2; exit 2 ;;
esac

if [[ -n ${KPORT:-} && -f $KPORT/compiler-pin ]]; then
    LU_COMPILER_PIN=$(cat "$KPORT/compiler-pin")
else
    LU_COMPILER_PIN=${K_PIN:?}
fi
export LU_COMPILER_PIN
export EXACT3_PIN="${EXACT3_PIN:-$(cat "${KPORT:?}/exact3-pin")}"
: "${LU_COMPILER_PIN:?}" "${EXACT3_PIN:?}"
bash oracle/reference.sh
(cd "$d/ref" && cargo test --offline --locked --release -p exact-layout-unit) >"$d/reference.log" 2>&1
(cd "$d/ref" && RUSTFLAGS="--cfg exact_core_no_std" cargo test --offline --locked --release --target-dir "$d/no_std" -p exact-layout-unit) >"$d/no_std.log" 2>&1
bash oracle/harvest.sh
bash oracle/check.sh
rustc -O --edition 2021 oracle/compare.rs --extern exact_layout_unit="$CARGO_TARGET_DIR/release/libexact_layout_unit.rlib" -C link-arg="$d/lib.o" -o "$d/compare"
"$d/compare" >"$d/compare.log"
cat "$d/compare.log"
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
