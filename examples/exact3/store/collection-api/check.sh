#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export S="$(cd "$CARGO_TARGET_DIR" && pwd)/collection-api"
mkdir -p "$S"
export CARGO_TARGET_DIR="$S/cargo" TMPDIR="$S" PYTHONDONTWRITEBYTECODE=1
export CARGO_PROFILE_RELEASE_LTO=false
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd)"
export CA_PIN="${K_PIN:?}" RUST_TEST_THREADS=4
if [[ -f "${KPORT:-}/compiler-pin" ]]; then export CA_PIN="$(cat "$KPORT/compiler-pin")"; fi
if [[ ${1:-} == audit ]]; then
    shift
    python3 oracle/audit.py "$@"
    exit
fi
if [[ ${1:-} == k ]]; then
    python3 oracle/replay.py k
    for target in native64 wasm32; do
        "$LASER" verify "$S/collection.lsrk" --lean --target="$target"
    done
    exit
fi
: "${RUST_TREE:?}" "${EXACT3_PIN:?}"
export RUST_TREE="$(cd "$RUST_TREE" && pwd)"
if [[ ${1:-} == bench ]]; then
    if [[ ! -x "$S/compare" ]]; then CARGO_TARGET_DIR="${S%/*}" ./check.sh; fi
    "$S/compare" bench
    exit
fi
(source oracle/stock.sh)
(source oracle/harvest.sh) > "$S/harvest.log"
gzip -dc oracle/vectors.gz | cmp - "$S/vectors"
cmp oracle/witness.lsrk "$S/witness.lsrk"
for script in replay packets traces large lexemes oversize pages limit retained; do
    python3 "oracle/$script.py"
done
export MALLOC_MMAP_THRESHOLD_=33554432
ulimit -s 65536
python3 oracle/suites.py "$@"
python3 oracle/owner.py
(source oracle/check.sh) 2>&1 | tee "$S/build.log"
PYTHONPATH=oracle python3 -c 'from suites import mutation_runs; mutation_runs()' "$@"
python3 oracle/audit.py "$@"
(source oracle/adapter/run.sh)
if [[ -f "${KPORT:-}/compiler-pin" ]]; then test "$CA_PIN" = "$(cat "$KPORT/compiler-pin")"; fi
python3 oracle/evidence.py
