#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    export CARGO_TARGET_DIR="$(mktemp -d)"
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export S="$(cd "$CARGO_TARGET_DIR" && pwd)/collection-api"
mkdir -p "$S"
export CARGO_TARGET_DIR="$S/cargo" TMPDIR="$S" PYTHONDONTWRITEBYTECODE=1
export CARGO_PROFILE_RELEASE_LTO=false
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd)"
export CA_PIN="${K_PIN:?}" RUST_TEST_THREADS=4
check_pin() {
    local reported="${LASER_PIN:-}"
    if [[ -n ${KPORT:-} && -f "$KPORT/compiler-pin" ]]; then
        reported="$(cat "$KPORT/compiler-pin")"
    fi
    if [[ ! $CA_PIN =~ ^[0-9a-f]{40}$ || $CA_PIN != "$reported" || $CA_PIN != "${LASER_PIN:-$CA_PIN}" ]]; then
        echo 'K_PIN must agree with the compiler pin file or LASER_PIN' >&2
        exit 1
    fi
}
check_pin
if [[ ${1:-} == audit ]]; then
    shift
    python3 oracle/audit.py "$@"
    exit
fi
if [[ ${1:-} == k ]]; then
    python3 oracle/replay.py k
    python3 oracle/preflight.py
    for target in native64 wasm32; do
        "$LASER" verify "$S/collection.lsrk" --lean --target="$target"
    done
    "$LASER" build "$S/collection.lsrk" --target=native64 --release --lean --static-lib "$S/libcollection.a"
    "$LASER" build "$S/collection.lsrk" --target=wasm32 --wasm-ld-arg=-zstack-size=524288 --release --lean -o "$S/run.wasm"
    exit
fi
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}"
: "${RUST_TREE:?}" "${EXACT3_PIN:?}"
export RUST_TREE="$(cd "$RUST_TREE" && pwd)"
if [[ ${1:-} == bench ]]; then
    if [[ ! -x "$S/compare" ]]; then CARGO_TARGET_DIR="${S%/*}" ./check.sh; fi
    "$S/compare" bench
    exit
fi
rustc -O oracle/unicode.rs -o "$S/unicode"
"$S/unicode" > "$S/unicode.table"
grep '^const CA_UNICODE:' messages.lsrk | cmp - "$S/unicode.table"
(source oracle/stock.sh)
(source oracle/harvest.sh) > "$S/harvest.log"
gzip -dc oracle/vectors.gz | cmp - "$S/vectors"
cmp oracle/witness.lsrk "$S/witness.lsrk"
cmp oracle/guards/source.lsrk "$S/served.lsrk"
for script in replay packets traces large lexemes oversize pages limit retained; do
    python3 "oracle/$script.py"
done
python3 oracle/preflight.py
export MALLOC_MMAP_THRESHOLD_=33554432
# Keep the host maximum on systems with a smaller hard stack limit.
if [[ $(ulimit -Hs) == unlimited ]] || (( $(ulimit -Hs) >= 65536 )); then ulimit -s 65536
else
    echo "Using host hard stack limit of $(ulimit -Hs) KiB" >&2
    ulimit -s "$(ulimit -Hs)"
fi
ulimit -s > "$S/stack-kib"
python3 oracle/suites.py "$@"
python3 oracle/owner.py
python3 oracle/reviewer.py
(source oracle/check.sh) 2>&1 | tee "$S/build.log"
PYTHONPATH=oracle python3 -c 'from suites import mutation_runs; mutation_runs()' "$@"
python3 oracle/audit.py "$@"
(source oracle/adapter/run.sh)
check_pin
python3 oracle/evidence.py
