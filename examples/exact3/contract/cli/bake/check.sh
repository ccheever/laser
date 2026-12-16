#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false
if [[ "${1:-}" == limits ]]; then exec python3 oracle/limits.py; fi
if [[ "${1:-}" == audit ]]; then exec ./oracle/campaign.sh "${@:2}"; fi
: "${RUST_TREE:?}"
if [[ $# == 0 || "${1:-}" == group ]]; then
    python3 oracle/limits.py > oracle/limits.json
fi
exec python3 -u oracle/check.py "$@"
