#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?point LASER at the pinned compiler}"
: "${CARGO_TARGET_DIR:=$(mktemp -d)/target}"
export CARGO_TARGET_DIR
export PW_WORK="${PW_WORK:-$(dirname "$CARGO_TARGET_DIR")/pw}"
mkdir -p "$PW_WORK"
export TMPDIR="$PW_WORK"
export PYTHONDONTWRITEBYTECODE=1
export PYTHONUNBUFFERED=1
export PYTHONOPTIMIZE=0
export CARGO_PROFILE_RELEASE_LTO=false
unset PW_CHANGE PW_OVERRIDE PW_SKIP
case ${1:-full} in
    full|bench)
        export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
        : "${RUST_TREE:?point RUST_TREE at the Exact3 checkout}"
        ;;
esac
python3 ../../base/refresh.py vendor/base
if [[ ${1:-full} == full ]]; then
    python3 oracle/audit.py verify
fi
if [[ ${1:-} == audit ]]; then
    python3 oracle/check.py quick
    exec python3 oracle/audit.py
fi
exec python3 oracle/check.py "$@"
