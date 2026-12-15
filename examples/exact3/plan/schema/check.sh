#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
if [[ "${1:-}" == mutations ]]; then
    shift
    exec python3 oracle/faults.py "$@"
fi
exec python3 oracle/check.py "$@"
