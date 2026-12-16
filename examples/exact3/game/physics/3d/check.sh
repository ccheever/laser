#!/usr/bin/env bash
set -euo pipefail
export CARGO_PROFILE_RELEASE_LTO=false
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-}/rust}"
export PYTHONDONTWRITEBYTECODE=1
export P3_BUILD="${P3_BUILD:-${CARGO_TARGET_DIR:?}/physics3d}"
if [[ "${1:-}" == audit ]]; then P3_BUILD="${P3_BUILD}_audit"; fi
mkdir -p "$P3_BUILD"
export TMPDIR="$P3_BUILD"
case "${1:-}" in
    ""|joined|build-joined) exec python3 oracle/combined.py "$@" ;;
    contact-limits) exec python3 oracle/contact_limits.py ;;
    inventory) exec python3 oracle/inventory.py ;;
    imports) exec python3 oracle/imports.py ;;
    fields) exec python3 -c 'import sys; sys.path.insert(0,"oracle"); from join import headers; print(headers(),end="")' ;;
    *) exec python3 oracle/check.py "$@" ;;
esac
