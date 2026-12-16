#!/usr/bin/env bash
set -euo pipefail
oracle="$(dirname "$0")/oracle"
python3 -B "$oracle/check.py" "$@"
if [[ $# -eq 0 ]]; then
  python3 -B "$oracle/refused.py"
fi
