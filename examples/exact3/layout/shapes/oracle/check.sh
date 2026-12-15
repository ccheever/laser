set -euo pipefail
source "$LANE_ROOT/lane-env.sh"
cd "$LANE_ROOT/laser/examples/exact3/layout/shapes"
d="$LANE_ROOT/scratch"
export TMPDIR="$d" PYTHONDONTWRITEBYTECODE=1
python3 oracle/reference.py
bash oracle/harvest.sh
cat vendor/unit/lib.lsrk model.lsrk geometry.lsrk edge.lsrk mask.lsrk spans.lsrk polygon.lsrk lib.lsrk > "$d/library.lsrk"
cat "$d/library.lsrk" exclusions.lsrk > "$d/shapes.lsrk"
python3 oracle/vectors.py
"$LASER" test "$d/shapes.lsrk" --target=native64 --json
for target in native64 wasm32; do
    for module in library shapes; do
        report="$d/$module-$target.json"
        "$LASER" verify "$d/$module.lsrk" --target="$target" --lean --json > "$report"
        python3 - "$report" <<'PY'
import json, sys
v = json.load(open(sys.argv[1]))
assert v["ok"] and v["lean_certify_ok"]
print(sys.argv[1], v["lean_approved_sites"], "/", v["lean_total_sites"], "approved")
PY
    done
done
r="$CARGO_TARGET_DIR/release"
for mode in release forced; do
    flags=(--release --lean)
    if [[ $mode = forced ]]; then flags+=(--force-all-checks); fi
    abi="$d/$mode"
    "$LASER" build "$d/shapes.lsrk" --target=native64 "${flags[@]}" --emit-abi "$abi" --json > "$d/build-$mode.json"
    clang -O3 -ffp-contract=off -std=c11 -c "$abi/shapes.c" -o "$abi/shapes.o"
    SHAPE_ABI="$abi" rustc --edition 2021 -O -C lto=thin -C panic=abort -C codegen-units=1 -L "dependency=$r/deps" \
        --extern exact_layout_shapes="$r/libexact_layout_shapes.rlib" \
        --extern exact_layout_unit="$r/libexact_layout_unit.rlib" \
        -C link-arg="$abi/shapes.o" oracle/compare.rs -o "$abi/compare"
    SHAPE_CASES="$abi/replay.jsonl" "$abi/compare"
    cmp "$abi/replay.jsonl" "$d/cases.jsonl"
    "$LASER" build "$d/shapes.lsrk" --target=wasm32 "${flags[@]}" -o "$abi/shapes.wasm"
    node oracle/replay.mjs "$abi/shapes.wasm" "$d/cases.jsonl"
done
