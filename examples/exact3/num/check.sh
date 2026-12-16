#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
resolve_tool() {
    local path
    path=$(command -v "$1")
    (cd "$(dirname "$path")" && printf '%s/%s\n' "$PWD" "$(basename "$path")")
}
LASER=$(resolve_tool "$LASER")
LASER_LEAN_CHECK=$(resolve_tool "$LASER_LEAN_CHECK")
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd)"
export d="$CARGO_TARGET_DIR/exact-num"
mkdir -p "$d"
export TMPDIR="$d" PYTHONDONTWRITEBYTECODE=1
if [[ ${1:-} != k ]]; then
    : "${RUST_TREE:?}"
    RUST_TREE="$(cd "$RUST_TREE" && pwd)"
fi
cd "$(dirname "$0")"
export NUM_DIR="$PWD"
python3 oracle/snapshot.py
if [[ ${1:-} == k ]]; then
    bash oracle/join.sh
    for target in native64 wasm32; do
        "$LASER" verify "$d/num.lsrk" --target="$target" --lean --json > "$d/$target.verify"
    done
    "$LASER" build "$d/num.lsrk" --release --lean --target=native64 --emit-abi "$d" --json > "$d/build.json"
    "$LASER" build "$d/num.lsrk" --release --lean --target=wasm32 -o "$d/num.wasm"
    exit
fi
if [[ ${1:-} == bench ]]; then
    exec bash oracle/bench.sh
fi
[[ $# == 0 ]] || exit 2
# Publish only after all stages succeed. Keep diagnostics under the supplied target directory.
rm -f evidence.json
python3 oracle/sweep.py
bash oracle/stock.sh 2>&1 | tee "$d/reference.log"
bash oracle/harvest.sh | tee "$d/harvest.log"
cmp "$d/extra.lsrk" oracle/vectors.lsrk
bash oracle/join.sh
cat "$d/direct.lsrk" "$d/extra.lsrk" > "$d/literals.lsrk"
"$LASER" test "$d/literals.lsrk" --target=native64 --json > "$d/literals.json"
python3 oracle/results.py "$d/literals.lsrk" "$d/literals.json"
bash oracle/build.sh | tee "$d/normal.log"
cp "$d/replay-build.json" "$d/normal-build.json"
bash oracle/build.sh --force-all-checks | tee "$d/all-checks.log"
bash oracle/integrate.sh 2>&1 | tee "$d/adapter.log"
python3 oracle/observe.py | tee "$d/observe.log"
python3 oracle/sensitivity.py | tee "$d/sensitivity.log"
python3 -u oracle/mutate.py | tee "$d/refused.log"
python3 oracle/batches.py | tee "$d/three-arm.log"
python3 oracle/evidence.py
