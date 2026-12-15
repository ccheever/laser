#!/usr/bin/env bash
set -eo pipefail
source "${LANE_ROOT:-$(cd "$(dirname "$0")/../../../../.." && pwd)}/lane-env.sh"
set -u
cd "$LANE_ROOT/laser/examples/exact3/store/collection-api"
export S="$LANE_ROOT/scratch" TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
export CA_PIN="$(cat "$KPORT/compiler-pin")"
if [[ ${1:-} == bench ]]; then
    "$S/compare" bench
    exit
fi
(source oracle/stock.sh)
(source oracle/harvest.sh) > "$S/harvest.log"
python3 oracle/replay.py
"$LASER" test "$S/replay.lsrk" --target=native64 2>&1 | tee "$S/replay.log"
(source oracle/check.sh) 2>&1 | tee "$S/build.log"
python3 oracle/mutate.py | tee "$S/mutations.log"
(source oracle/adapter/run.sh)
test "$CA_PIN" = "$(cat "$KPORT/compiler-pin")"
python3 oracle/evidence.py
