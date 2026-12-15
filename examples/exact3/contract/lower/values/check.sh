#!/usr/bin/env bash
set -euo pipefail
export CARGO_PROFILE_RELEASE_LTO=false
export PYTHONDONTWRITEBYTECODE=1
if [[ $# -eq 1 && $1 == audit ]]; then
    exec python3 -B "$(dirname "$0")/oracle/audit.py"
fi
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
