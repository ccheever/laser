#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    export CARGO_TARGET_DIR="$(mktemp -d "${TMPDIR:-/tmp}/apple-world.XXXXXXXX")"
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export AW_REPORTS="$CARGO_TARGET_DIR/aw/reports"
case "${1:-check}" in
    wasm|k|replay|mutations) ;;
    *) export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}" ;;
esac
export CARGO_PROFILE_RELEASE_LTO=false
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
source oracle/sdk.sh
contacts() {
    CARGO_TARGET_DIR="$CARGO_TARGET_DIR/two-contacts" python3 -B oracle/contacts.py
}
if [[ $# -eq 0 || "$1" == check ]]; then
    status=0
    echo "Run evidence in $AW_REPORTS"
    # A failed suite writes evidence and still needs its repeats. An interrupted
    # build has no binaries to repeat. Never consume last run's artifacts.
    python3 -B oracle/check.py check || status=$?
    if [[ ! -s "$AW_REPORTS/evidence.json" ]]; then
        echo "Core check incomplete. No repeatable suite was produced." >&2
        exit 1
    fi
    python3 -B oracle/repeat.py || status=$?
    contacts || status=$?
    python3 -B oracle/summary.py || status=$?
    exit "$status"
elif [[ "$1" == contacts ]]; then
    contacts
else
    exec python3 -B oracle/check.py "$@"
fi
