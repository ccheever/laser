#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    export CARGO_TARGET_DIR="$(mktemp -d "${TMPDIR:-/tmp}/apple-world.XXXXXXXX")"
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}"
export CARGO_PROFILE_RELEASE_LTO=false
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
source oracle/sdk.sh
contacts() {
    CARGO_TARGET_DIR="$CARGO_TARGET_DIR/two-contacts" python3 -B oracle/contacts.py
}
if [[ $# -eq 0 || "$1" == check ]]; then
    status=0
    python3 -B oracle/check.py check || status=$?
    python3 -B oracle/repeat.py || status=$?
    contacts || status=$?
    python3 -B oracle/summary.py || status=$?
    exit "$status"
elif [[ "$1" == contacts ]]; then
    contacts
else
    exec python3 -B oracle/check.py "$@"
fi
