#!/bin/bash
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
cd "$(dirname "$0")"
export CARGO_TARGET_DIR="${RC_GROUP_TARGET:-$CARGO_TARGET_DIR}"
export CARGO_PROFILE_RELEASE_LTO=false CARGO_NET_OFFLINE=true
export PYTHONDONTWRITEBYTECODE=1 PATH="$HOME/.bun-1.4.5/bin:$PATH"
if [[ -z "${RUST_TREE:-}" && -n "${LANE_ROOT:-}" ]]; then
    export RUST_TREE="$LANE_ROOT/rust"
fi
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-rust}}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export TMPDIR="$CARGO_TARGET_DIR"
mode=${1:-check}
case "$mode" in
    bench) python3 oracle/bench.py && exec python3 oracle/compare.py bench ;;
    smoke|record|build) exec python3 oracle/linked.py "$mode" ;;
    check) ;;
    *) echo 'usage: ./check.sh [build|smoke|check|bench|record]' >&2; exit 2 ;;
esac
python3 oracle/linked.py check
python3 oracle/rowcheck.py check bands.lsrk arrivals.lsrk
python3 oracle/planecheck.py check
python3 oracle/routecheck.py check
python3 oracle/subcheck.py check
python3 oracle/compare.py
python3 oracle/samples.py
python3 oracle/verify_sweeps.py
if [[ "${RC_JOIN_CHECK:-}" != 1 ]]; then
    python3 oracle/integrate.py
fi
