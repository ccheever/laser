#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ -f "${LANE_ROOT:-}/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
export SESSION_TYPES="$(cd .. && pwd)/types.lsrk"
export TMPDIR="${CARGO_TARGET_DIR:?}"
export PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR" oracle/retested
command='if test -f "${LANE_ROOT:-}/lane-env.sh"; then source "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/sweep.py'
result=0
for file in "$@"; do
    feature=${file%.lsrk}
    test -f "$feature.lsrk"
    status=0
    kmutate "$feature.lsrk" --root . --max 40 --jobs 2 \
      --fast "$command $feature" --run "$command whole" \
      --out "oracle/retested/$feature.tsv" || status=$?
    if ((status)); then
        [[ "$status" = 1 ]] && grep -q SURVIVED "oracle/retested/$feature.tsv" || exit "$status"
        result=1
    fi
    python3 -B oracle/fingerprint.py "$feature"
done
exit "$result"
