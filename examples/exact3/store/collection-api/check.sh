#!/usr/bin/env bash
set -eo pipefail
source "${LANE_ROOT:-$(cd "$(dirname "$0")/../../../../.." && pwd)}/lane-env.sh"
set -u
cd "$LANE_ROOT/laser/examples/exact3/store/collection-api"
export S="$LANE_ROOT/scratch" TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
export CA_PIN="$(cat "$KPORT/compiler-pin")" RUST_TEST_THREADS=4
if [[ ${1:-} == bench ]]; then
    if [[ ! -x "$S/compare" ]]; then ./check.sh; fi
    "$S/compare" bench
    exit
fi
(source oracle/stock.sh)
(source oracle/harvest.sh) > "$S/harvest.log"
for script in replay packets traces large lexemes oversize pages limit retained; do
    python3 "oracle/$script.py"
done
ulimit -s 65536
python3 oracle/suites.py "$@"
python3 oracle/owner.py
(source oracle/check.sh) 2>&1 | tee "$S/build.log"
PYTHONPATH=oracle python3 -c 'from suites import mutation_runs; mutation_runs()' "$@"
(source oracle/adapter/run.sh)
test "$CA_PIN" = "$(cat "$KPORT/compiler-pin")"
python3 oracle/evidence.py
