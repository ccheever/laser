#!/bin/bash
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
cd "$(dirname "$0")/.."
export TMPDIR="${CARGO_TARGET_DIR}/../study/tmp" PYTHONDONTWRITEBYTECODE=1
out="$CARGO_TARGET_DIR/../audit"
mkdir -p "$TMPDIR" "$out"
status=0
for file in "$@"; do
    name="${file%.lsrk}"
    kmutate "$file" --root . --timeout 60 --jobs 1 --max "${MAX_FAULTS:-40}" --out "$out/${name//\//_}.tsv" \
        --run "if [ -n \"\${LANE_ROOT:-}\" ]; then . \"\$LANE_ROOT/lane-env.sh\"; fi; python3 oracle/audit.py '$name'" || status=1
done
exit "$status"
