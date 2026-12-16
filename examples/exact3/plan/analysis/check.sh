#!/usr/bin/env bash
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false
if [[ $# == 0 || $1 == shared || $1 == values ]]; then
    python3 "$(dirname "$0")/shared/check.py"
    if [[ $# == 1 && $1 == shared ]]; then exit 0; fi
fi
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}" "${RUST_TREE:?}"
export PA_RUSTC="${RUSTC:-rustc}"
exec python3 "$(dirname "$0")/oracle/run.py" "$@"
