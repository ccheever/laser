#!/usr/bin/env bash
set -euo pipefail
# All oracle imports must resolve from this checkout, including the
# lead's helpers when invoked by a standalone or staged group.
unset PYTHONPATH
oracle="$(dirname "$0")/oracle"
python3 -B "$oracle/check.py" "$@"
if [[ $# -eq 0 ]]; then
  python3 -B "$oracle/refused.py"
  python3 -B "$oracle/pins.py"
fi
