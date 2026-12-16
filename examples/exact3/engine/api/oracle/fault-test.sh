#!/usr/bin/env bash
set -euo pipefail
# kmutate runs each command in a new temporary copy of the crate.
test -n "$KMUTATE_ROOT"
export PYTHONDONTWRITEBYTECODE=1 EA_BUILD="$PWD"
if [[ ${1:-} == matrix ]]; then
    cat vendor/base/text.lsrk oracle/matrix.lsrk oracle/vectors/matrix.lsrk oracle/matrix-limits.lsrk > scan.lsrk
    "$LASER" lower-k scan.lsrk | "$EA_PILOT"
    exit
fi
python3 oracle/join.py scan.lsrk
python3 oracle/pack.py --committed >/dev/null
if [[ ${1:-} == bounds ]]; then cat oracle/fault-guards.lsrk >> scan.lsrk; fi
cat oracle/replay.lsrk stock.lsrk >> scan.lsrk
"$LASER" lower-k scan.lsrk | "$EA_PILOT"
