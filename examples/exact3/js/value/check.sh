#!/usr/bin/env bash
set -euo pipefail
ulimit -c 0
absolute() { python3 -c 'import sys, pathlib; print(pathlib.Path(sys.argv[1]).resolve())' "$1"; }
if [[ $LASER == */* ]]; then export LASER="$(absolute "$LASER")"; fi
if [[ $LASER_LEAN_CHECK == */* ]]; then export LASER_LEAN_CHECK="$(absolute "$LASER_LEAN_CHECK")"; fi
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    CARGO_TARGET_DIR="$(mktemp -d)"
    echo "Temporary build directory $CARGO_TARGET_DIR"
fi
export CARGO_TARGET_DIR="$(absolute "$CARGO_TARGET_DIR")"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export LASER_CACHE_DIR="$(absolute "${LASER_CACHE_DIR:?}")"
if [[ ${1:-} != build && -z ${RUST_TREE:-} ]]; then export RUST_TREE="${EXACT3_BASE:-}"; fi
if [[ -n ${RUST_TREE:-} ]]; then export RUST_TREE="$(absolute "$RUST_TREE")"; fi
cd "$(dirname "$0")"
export JV_OUT="$CARGO_TARGET_DIR/js-value"
d="$JV_OUT"
mkdir -p "$d" "$LASER_CACHE_DIR"
export TMPDIR="$d" PYTHONDONTWRITEBYTECODE=1
python3 oracle/snapshot.py
python3 oracle/join.py "$d/value.lsrk"
python3 oracle/audit.py "$d/value.lsrk" oracle/abi.lsrk
build_native() {
    "$LASER" build "$d/value.lsrk" --target=native64 --release --lean --emit-abi "$d" --static-lib "$d/libjv.a" --json > "$d/native.json"
}
if [[ ${1:-} == bench ]]; then
    build_native
    bash oracle/link.sh bench
    "$d/run_bench"
    exit
fi
if [[ ${1:-} == build ]]; then build_native; exit; fi
: "${RUST_TREE:?supply the Exact3 checkout for the full comparison}"
python3 oracle/provenance.py start
rustc --edition 2024 -O oracle/unicode.rs -o "$d/unicode"
"$d/unicode" > "$d/unicode.lsrk"
cmp unicode.lsrk "$d/unicode.lsrk"
(cd "$RUST_TREE" && cargo test --offline --locked --release -p exact-js-value) > "$d/rust.log" 2>&1
python3 oracle/cases.py
bash oracle/link.sh harvest
"$d/run_harvest" "$d/vectors"
python3 oracle/sample.py
python3 oracle/replay.py
cat "$d/value.lsrk" oracle/abi.lsrk "$d/batches.lsrk" > "$d/check.lsrk"
pids=()
# Let siblings drain on a failure so another check can reuse scratch.
trap 'wait' EXIT
for group in writer reader shapes; do
    "$LASER" test "$d/$group.lsrk" --target=native64 --json > "$d/$group.json" &
    pids+=("$!")
done
"$LASER" test "$d/check.lsrk" --target=native64 --json | tee "$d/tests.json"
python3 oracle/mutate.py
"$LASER" verify "$d/value.lsrk" --lean --target=native64 --json > "$d/verify.json"
build_native
bash oracle/link.sh value
"$d/run_value" "$d/vectors" | tee "$d/diff.log"
bash oracle/sanitize.sh | tee "$d/san.log"
for pid in "${pids[@]}"; do wait "$pid"; done
trap - EXIT
cat "$d"/{writer,reader,shapes}.json
bash oracle/adapter/test.sh > "$d/adapter.log" 2>&1
python3 oracle/refusals.py | tee "$d/refusals.log"
python3 oracle/wasm-linker.py
export PATH="$d/bin:$PATH"
cat types.lsrk index.lsrk > "$d/index.lsrk"
"$LASER" build "$d/index.lsrk" --target=wasm32 --release --lean -o "$d/index.wasm"
node oracle/wasm.js "$d/index.wasm"
if "$LASER" build "$d/value.lsrk" --target=wasm32 --release --lean -o "$d/value.wasm" > "$d/wasm.log" 2>&1; then
    echo 'Full Wasm now builds. Update the Wasm driver.' >&2
    exit 1
fi
grep -m1 'LaserArena' "$d/wasm.log"
python3 oracle/provenance.py finish
python3 oracle/evidence.py
