#!/usr/bin/env bash
set -euo pipefail
: "${LASER:?set LASER}" "${LASER_LEAN_CHECK:?set LASER_LEAN_CHECK}" "${LASER_CACHE_DIR:?set LASER_CACHE_DIR}"
mkdir -p "$LASER_CACHE_DIR"
LASER_CACHE_DIR=$(cd "$LASER_CACHE_DIR" && pwd -P)
source "$(dirname "$0")/oracle/env.sh"
if [[ ${1:-} == bench ]]; then
    bash oracle/run.sh bench
    exit
fi
if [[ $# != 0 ]]; then echo "usage: ./check.sh [bench]" >&2; exit 2; fi
export SVG_PIN="${LASER_PIN:-dc92ac9bdf9c69cb80b57c2959c232341494323a}"
printf '{"passed": false}\n' >evidence.json
tool_digest() {
    cksum "$(command -v "$LASER")" "$(command -v "$LASER_LEAN_CHECK")"
}
before=$(tool_digest)
(cd "$R" && cargo test --offline --locked --release -p exact-svg-parse) 2>&1 | tee "$D/stock.log"
bash oracle/reference.sh 2>&1 | tee "$D/reference.log"
bash oracle/run.sh 2>&1 | tee "$D/svg.log"
python3 oracle/mutate.py 2>&1 | tee "$D/mutations.log"
bash oracle/integrate.sh 2>&1 | tee "$D/integration.log"
# Run the partial row last so its failing comparisons leave all other evidence.
status=0
"$D/arcs" >"$D/rust-arcs.txt" 2>"$D/arcs.log" || status=$?
cat "$D/arcs.log"
test "$before" = "$(tool_digest)" || { echo "Compiler changed during run" >&2; exit 1; }
python3 oracle/evidence.py "$status"
exit "$status"
