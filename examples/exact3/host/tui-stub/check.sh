#!/usr/bin/env bash
if [[ -f "${LANE_ROOT:-}/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/tui/tmp"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
case "${1:-check}" in
    check|record|seam|prefixes) python3 -E -B oracle/seams.py ;;
esac
case "${1:-check}" in
    credit-bench) exec python3 -E -B oracle/credit_bench.py ;;
    payload-bench) exec python3 -E -B oracle/payload_bench.py ;;
    prefixes) exec python3 -E -B oracle/prefixes.py ;;
    seam) exec python3 -E -B shared/oracle/rows.py seam ;;
    units) shift; exec python3 -E -B oracle/reload_units.py "$@" ;;
    mutate) shift; exec python3 -E -B oracle/mutate.py "$@" ;;
    k|replay) ;;
    check|record|bench|surface-bench) : "${RUST_TREE:?point RUST_TREE at the Exact3 checkout}" ;;
    *) echo "usage: ./check.sh [check|k|replay|record|mutate|bench|surface-bench|seam|prefixes|payload-bench|credit-bench|units]" >&2; exit 2 ;;
esac
exec python3 -E -B oracle/check.py "$@"
