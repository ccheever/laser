#!/usr/bin/env bash
set -euo pipefail
export PLAN_SRC="$(cd "$(dirname "$0")/.." && pwd)"
source "$PLAN_SRC/oracle/setup.sh"
exec python3 "$PLAN_SRC/collection_tests/oracle/check.py"
