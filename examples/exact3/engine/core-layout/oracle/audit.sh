#!/bin/bash
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
cd "$(dirname "$0")/.."
export TMPDIR="${CARGO_TARGET_DIR}/../study/tmp" PYTHONDONTWRITEBYTECODE=1
out="$CARGO_TARGET_DIR/../audit"
mkdir -p "$TMPDIR" "$out"
# Keep copies small on the shared machine. No Cargo builds in this sweep.
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
for file in *.lsrk leaf/*.lsrk oracle/{*.lsrk,tree.py,audit.py,vectors.txt,wasm.cjs} \
    vendor/layout/api/{shared,core/budget,tree/job_tree,tree/order,tree/undo}.lsrk vendor/base/003/text.lsrk; do
    mkdir -p "$stage/$(dirname "$file")"
    cp "$file" "$stage/$file"
done
cd "$stage"
status=0
for file in "$@"; do
    name="${file%.lsrk}"
    kmutate "$file" --root . --timeout 60 --jobs 1 --max "${MAX_FAULTS:-12}" --out "$out/${name//\//_}.tsv" \
        --run "if [ -n \"\${LANE_ROOT:-}\" ]; then . \"\$LANE_ROOT/lane-env.sh\"; fi; python3 oracle/audit.py '$name'" || status=1
done
exit "$status"
