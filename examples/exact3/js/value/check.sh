#!/usr/bin/env bash
set -euo pipefail
ulimit -c 0
export CARGO_PROFILE_RELEASE_LTO=false
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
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
build_native
bash oracle/link.sh value
# Reserve two slots for Cargo once the slab and shape batches finish.
# The ordered cache sequence can run during integration.
trap 'wait' EXIT
"$LASER" test "$d/trace.lsrk" --target=native64 --pilot-fuel 4000000000 --json > "$d/trace.json" &
trace=$!
"$LASER" test "$d/shapes.lsrk" --target=native64 --pilot-fuel 200000000 --json > "$d/shapes.json" &
shapes=$!
"$LASER" test "$d/check.lsrk" --target=native64 --json > "$d/tests.json" &
tests=$!
"$LASER" test "$d/writer.lsrk" --target=native64 --json > "$d/writer.json"
"$LASER" test "$d/reader.lsrk" --target=native64 --json > "$d/reader.json"
wait "$shapes"
bash oracle/adapter/test.sh > "$d/adapter.log" 2>&1 &
integration=$!
wait "$tests"
cat "$d/tests.json"
python3 oracle/mutate.py
"$LASER" verify "$d/value.lsrk" --lean --target=native64 --json > "$d/verify.json"
"$d/run_value" "$d/vectors" | tee "$d/diff.log"
bash oracle/sanitize.sh | tee "$d/san.log"
wait "$trace"
if ! wait "$integration"; then
    tail -n 40 "$d/adapter.log" >&2
    exit 1
fi
trap - EXIT
cat "$d"/{writer,reader,shapes,trace,grammar}.json
python3 oracle/refusals.py | tee "$d/refusals.log"
python3 oracle/wasm-linker.py
export PATH="$d/bin:$PATH"
cat types.lsrk index.lsrk > "$d/index.lsrk"
"$LASER" build "$d/index.lsrk" --target=wasm32 --release --lean -o "$d/index.wasm"
node oracle/wasm.js "$d/index.wasm" | tee "$d/index.log"
"$LASER" build "$d/value.lsrk" --target=wasm32 --release --lean -o "$d/value.wasm" --json > "$d/wasm.json"
node oracle/wasm-full.js "$d/value.wasm" "$d/vectors" | tee "$d/wasm-results.json"
python3 oracle/provenance.py finish
python3 oracle/evidence.py
