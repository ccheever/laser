#!/usr/bin/env bash
source "${LANE_ROOT:-$(dirname "$0")/../../../../..}/lane-env.sh"
set -euo pipefail
cd "$LANE_ROOT/laser/examples/exact3/layout/shapes"
d="$LANE_ROOT/scratch"
mkdir -p "$d"
export TMPDIR="$d" PYTHONDONTWRITEBYTECODE=1
export npm_config_cache="$d/npm" npm_config_offline=true npm_config_update_notifier=false
case "${1:-}" in
    "") rm -f evidence.json ;;
    bench) ;;
    *) echo "Usage: ./check.sh [bench]" >&2; exit 2 ;;
esac
export SHAPE_PIN="$(cat "$KPORT/compiler-pin")"
export EXACT_PIN="$(cat "$KPORT/exact3-pin")"
test "$EXACT_PIN" = fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f
python3 oracle/reference.py 2>&1 | tee "$d/reference.log"
bash oracle/harvest.sh | tee "$d/harvest.log"
cat vendor/unit/lib.lsrk model.lsrk geometry.lsrk edge.lsrk mask.lsrk spans.lsrk polygon.lsrk lib.lsrk > "$d/library.lsrk"
cat "$d/library.lsrk" exclusions.lsrk > "$d/shapes.lsrk"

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
bash oracle/adapter/run.sh

for mode in release forced; do
    flags=(--release --lean)
    if [[ $mode = forced ]]; then flags+=(--force-all-checks); fi
    abi="$d/$mode"
    build_comparison "$mode" "${flags[@]}"
    SHAPE_CASES="$abi/replay.jsonl" "$abi/compare" | tee "$abi/native.log"
    cmp "$abi/replay.jsonl" "$d/cases.jsonl"
    "$LASER" build "$d/shapes.lsrk" --target=wasm32 "${flags[@]}" -o "$abi/shapes.wasm"
    node oracle/replay.mjs "$abi/shapes.wasm" "$d/cases.jsonl" | tee "$abi/wasm.log"
done
(cd "$LANE_ROOT/laser" && npm run check) | tee "$d/gate.log"
python3 oracle/evidence.py
