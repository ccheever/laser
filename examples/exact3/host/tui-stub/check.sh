#!/usr/bin/env bash
if [[ -f "${LANE_ROOT:-}/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}"
mode="${1:-check}"
if [[ "$mode" == build ]]; then
    base="${CARGO_TARGET_DIR:-${TMPDIR:-/tmp}}/tui"
    mkdir -p "$base"
    TMPDIR=$(mktemp -d "$base/build.XXXXXXXX")
    export TMPDIR LASER_CACHE_DIR="${LASER_CACHE_DIR:-$TMPDIR/cache}"
    mkdir -p "$LASER_CACHE_DIR"
    exec python3 -E -B oracle/build.py
fi
: "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/tui/tmp"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
case "$mode" in
    check|record|seam|prefixes) python3 -E -B oracle/seams.py ;;
esac
case "$mode" in
    outbound-bench) exec python3 -E -B oracle/serve_bench.py ;;
    credit-bench) exec python3 -E -B oracle/credit_bench.py ;;
    payload-bench) exec python3 -E -B oracle/payload_bench.py ;;
    prefixes) exec python3 -E -B oracle/prefixes.py ;;
    seam) exec python3 -E -B shared/oracle/rows.py seam ;;
    units) shift; exec python3 -E -B oracle/reload_units.py "$@" ;;
    mutate) shift; exec python3 -E -B oracle/mutate.py "$@" ;;
    k|replay) ;;
    check|record|bench|surface-bench) : "${RUST_TREE:?point RUST_TREE at the Exact3 checkout}" ;;
    *) echo "usage: ./check.sh [check|build|k|replay|record|mutate|bench|surface-bench|seam|prefixes|payload-bench|credit-bench|outbound-bench|units]" >&2; exit 2 ;;
esac
# The runtime probes link a smaller archive and run Wasm with fixtures.
# Exercise the exact production command before starting the Rust oracle.
if [[ "$mode" == check || "$mode" == record ]]; then
    ./check.sh build
fi
exec python3 -E -B oracle/check.py "$@"
