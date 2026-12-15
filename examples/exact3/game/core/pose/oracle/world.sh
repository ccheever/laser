#!/usr/bin/env bash
set -euo pipefail
cd "$TMPDIR"
python3 "$POSE/oracle/join.py" world > world.lsrk
"$LASER" test world.lsrk --json | tee world.json
