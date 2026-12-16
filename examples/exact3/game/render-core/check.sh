#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-rust}}"
export CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
work=$(mktemp -d "$CARGO_TARGET_DIR/render.XXXXXXXX")
export TMPDIR="$work"
echo "Build and logs in $work"
export PATH="$HOME/.bun-1.4.5/bin:$PATH"
mode=${1:-check}
case "$mode" in
    profile|bench)
        python3 oracle/imports.py "$work" "$mode"
        python3 oracle/aggregate.py "$work" build
        python3 oracle/schedule/check.py "$work" "$mode"
        if [[ "$mode" == bench ]]; then
            python3 oracle/uniform_bench.py "$work"
            python3 oracle/sections.py "$work" hook_section lease_section slot_section epoch_section zero_section emit_section cache_section msaa_section name_section lazy_section allocation_section hint_section
            (cd storage && ./check.sh bench)
        fi
        exit 0 ;;
    check|build) ;;
    *) echo "usage: ./check.sh [check|build|bench|profile]" >&2; exit 2 ;;
esac
python3 oracle/imports.py "$work" "$mode"
if [[ "$mode" == check ]]; then
    python3 oracle/shared.py "$work"
    python3 oracle/contracts.py "$work"
fi
failed=0
python3 oracle/aggregate.py "$work" "$mode" || failed=1
if [[ "$mode" == check && -d "$work/examples/exact3/game/render-core" ]]; then
    (cd "$work/examples/exact3/game/render-core" && python3 oracle/schedule/check.py "$work" "$mode") || failed=1
else
    python3 oracle/schedule/check.py "$work" "$mode" || failed=1
fi
if [[ "$failed" == 1 ]]; then exit 1; fi
if [[ "$mode" == check ]]; then
    python3 oracle/publish.py "$work"
fi
