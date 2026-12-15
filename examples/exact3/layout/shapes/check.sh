#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then CARGO_TARGET_DIR=$(python3 -c 'import tempfile; print(tempfile.mkdtemp(prefix="shapes-"))'); fi
: "${LASER_CACHE_DIR:=$CARGO_TARGET_DIR/laser-cache}"
if [[ ${1:-} != k ]]; then
    : "${RUST_TREE:=${EXACT3_BASE:-}}"
    : "${RUST_TREE:?Set RUST_TREE to the pinned Exact3 checkout}"
    test -d "$RUST_TREE/layout/shapes"
    export RUST_TREE="$(cd "$RUST_TREE" && pwd)"
fi
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd)"
cd "$(dirname "$0")"
d="$CARGO_TARGET_DIR/shapes-check"
mkdir -p "$d"
export TMPDIR="$d" PYTHONDONTWRITEBYTECODE=1
export npm_config_cache="$d/npm" npm_config_offline=true npm_config_update_notifier=false
. oracle/join.sh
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
export SHAPE_PIN="${K_PIN:-${LASER_PIN:?}}" EXACT_PIN="${EXACT3_PIN:?}"
rustc --version | tee "$d/rustc.log"
cargo --version | tee "$d/cargo.log"
pinned=$(sed -n 's/^channel = "\(.*\)"/\1/p' "$RUST_TREE/rust-toolchain.toml")
grep -F "rustc $pinned " "$d/rustc.log"
grep -F "cargo $pinned " "$d/cargo.log"
python3 oracle/reference.py 2>&1 | tee "$d/reference.log"
bash oracle/harvest.sh | tee "$d/harvest.log"

build_comparison() {
    local abi="$d/$1"
    shift
    "$LASER" build "$d/shapes.lsrk" --target=native64 "$@" --emit-abi "$abi" --json > "$d/build-${abi##*/}.json"
    clang -O3 -ffp-contract=off -std=c11 -c "$abi/shapes.c" -o "$abi/shapes.o"
    python3 oracle/link.py "${abi##*/}"
}

if [[ ${1:-} == bench ]]; then
    build_comparison release --release --lean
    python3 oracle/measure.py
    exit
fi

"$LASER" test "$d/shapes.lsrk" --target=native64 --json | tee "$d/tests.json"
# Both stages read the completed Rust stream and build separate K files.
python3 oracle/mutations.py >"$d/mutations.log" 2>&1 &
mutations=$!
failed=0
python3 oracle/vectors.py || failed=1
wait "$mutations" || failed=1
cat "$d/mutations.log"
if [[ $failed != 0 ]]; then exit 1; fi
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
    if [[ $mode == release ]]; then
        "$abi/compare" math | tee "$d/hypot.log"
        "$abi/compare" pyth | tee "$d/pyth.log"
        "$abi/compare" near | tee "$d/near.log"
    fi
    "$LASER" build "$d/shapes.lsrk" --target=wasm32 "${flags[@]}" -o "$abi/shapes.wasm"
    node oracle/replay.mjs "$abi/shapes.wasm" "$d/cases.jsonl" | tee "$abi/wasm.log"
done
if git -C ../../../.. ls-files --error-unmatch package.json >/dev/null 2>&1; then
    (cd ../../../.. && npm run check) | tee "$d/gate.log"
else
    echo 'Skipped npm run check in source export without the repository index' | tee "$d/gate.log"
fi
python3 oracle/evidence.py
