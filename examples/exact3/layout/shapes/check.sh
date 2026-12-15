#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd)"
d="$CARGO_TARGET_DIR/shapes-check"
mkdir -p "$d"
export TMPDIR="$d" PYTHONDONTWRITEBYTECODE=1
export npm_config_cache="$d/npm" npm_config_offline=true npm_config_update_notifier=false
norm=portable.lsrk
if [[ $(uname -sm) == "Darwin arm64" ]]; then norm=darwin.lsrk; fi
cat vendor/unit/lib.lsrk hypot.lsrk "$norm" model.lsrk geometry.lsrk edge.lsrk mask.lsrk spans.lsrk polygon.lsrk lib.lsrk > "$d/library.lsrk"
cat "$d/library.lsrk" hypot_vectors.lsrk exclusions.lsrk > "$d/shapes.lsrk"
case "${1:-}" in
    "") ;;
    k)
        "$LASER" build "$d/library.lsrk" --target=native64 --release --lean --emit-abi "$d/native"
        "$LASER" build "$d/library.lsrk" --target=wasm32 --release --lean -o "$d/library.wasm"
        "$LASER" test "$d/shapes.lsrk" --target=native64 --json
        exit ;;
    bench) ;;
    *) echo "Usage: ./check.sh [k|bench]" >&2; exit 2 ;;
esac
: "${RUST_TREE:?}"
test -d "$RUST_TREE/layout/shapes"
export RUST_TREE="$(cd "$RUST_TREE" && pwd)"
export SHAPE_PIN="${K_PIN:-dc92ac9bdf9c69cb80b57c2959c232341494323a}"
export EXACT_PIN="${EXACT3_PIN:-fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f}"
test "$EXACT_PIN" = fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f
python3 oracle/reference.py 2>&1 | tee "$d/reference.log"
bash oracle/harvest.sh | tee "$d/harvest.log"

build_comparison() {
    local abi="$d/$1" r="$CARGO_TARGET_DIR/release"
    shift
    "$LASER" build "$d/shapes.lsrk" --target=native64 "$@" --emit-abi "$abi" --json > "$d/build-${abi##*/}.json"
    clang -O3 -ffp-contract=off -std=c11 -c "$abi/shapes.c" -o "$abi/shapes.o"
    SHAPE_ABI="$abi" rustc --edition 2021 -O -C lto=thin -C panic=abort -C codegen-units=1 -L "dependency=$r/deps" \
        --extern exact_layout_shapes="$r/libexact_layout_shapes.rlib" \
        --extern exact_layout_unit="$r/libexact_layout_unit.rlib" \
        -C link-arg="$abi/shapes.o" oracle/compare.rs -o "$abi/compare"
}

if [[ ${1:-} == bench ]]; then
    build_comparison release --release --lean
    python3 oracle/measure.py
    exit
fi

python3 oracle/vectors.py
"$LASER" test "$d/shapes.lsrk" --target=native64 --json | tee "$d/tests.json"
python3 oracle/mutations.py | tee "$d/mutations.log"
for target in native64 wasm32; do
    for module in library shapes; do
        "$LASER" verify "$d/$module.lsrk" --target="$target" --lean --json > "$d/$module-$target.json"
    done
done
"$LASER" build "$d/library.lsrk" --target=native64 --release --lean --emit-abi "$d/native" --json > "$d/build-library.json"
clang -O3 -ffp-contract=off -std=c11 -c "$d/native/library.c" -o "$d/native/library.o"
python3 oracle/hypot_check.py | tee "$d/hypot.log"
bash oracle/adapter/run.sh

for mode in release forced; do
    flags=(--release --lean)
    if [[ $mode = forced ]]; then flags+=(--force-all-checks); fi
    abi="$d/$mode"
    build_comparison "$mode" "${flags[@]}"
    SHAPE_CASES="$abi/replay.jsonl" "$abi/compare" | tee "$abi/native.log"
    cmp "$abi/replay.jsonl" "$d/cases.jsonl"
    if [[ $mode == release ]]; then "$abi/compare" pyth | tee "$d/pyth.log"; fi
    "$LASER" build "$d/shapes.lsrk" --target=wasm32 "${flags[@]}" -o "$abi/shapes.wasm"
    node oracle/replay.mjs "$abi/shapes.wasm" "$d/cases.jsonl" | tee "$abi/wasm.log"
done
(cd ../../../.. && npm run check) | tee "$d/gate.log"
python3 oracle/evidence.py
