#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?set LASER}"
exec python3 "$(dirname "$0")/check.py" "$@"
