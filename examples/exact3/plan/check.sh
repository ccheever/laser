#!/usr/bin/env bash
export PLAN_SRC="$(cd "$(dirname "$0")" && pwd)"
if [[ "$#" == 1 && "$1" == build ]]; then
    set -euo pipefail
    export PYTHONDONTWRITEBYTECODE=1 TMPDIR="$(dirname "$CARGO_TARGET_DIR")"
    mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
    python3 "$PLAN_SRC/oracle/base_snapshot.py"
    exec python3 "$PLAN_SRC/oracle/build.py"
fi
source "$PLAN_SRC/oracle/setup.sh"
exec python3 "$PLAN_SRC/oracle/check.py" "$@"
