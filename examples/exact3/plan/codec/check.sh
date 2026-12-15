#!/usr/bin/env bash
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
export PYTHONDONTWRITEBYTECODE=1
export TMPDIR="$(dirname "${CARGO_TARGET_DIR:?}")"
mkdir -p "$TMPDIR" "${LASER_CACHE_DIR:?}"
if [[ "${1:-}" != emit ]]; then
    export PLAN_SRC="$(cd "$(dirname "$0")/.." && pwd)"
    source "$PLAN_SRC/oracle/setup.sh"
fi
exec python3 "$here/oracle/check.py" "$@"
