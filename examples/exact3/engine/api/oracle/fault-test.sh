#!/usr/bin/env bash
set -euo pipefail
# kmutate runs each command in a new temporary copy of the crate.
test -n "$KMUTATE_ROOT"
export PYTHONDONTWRITEBYTECODE=1 EA_BUILD="$PWD"
python3 oracle/join.py scan.lsrk
python3 oracle/pack.py --committed >/dev/null
cat oracle/replay.lsrk stock.lsrk >> scan.lsrk
"$LASER" lower-k scan.lsrk | "$EA_PILOT"
