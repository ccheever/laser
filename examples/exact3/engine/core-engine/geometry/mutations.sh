#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -euo pipefail
cd "$(dirname "$0")"
source ../oracle/env.sh
export TMPDIR="$CARGO_TARGET_DIR/core-engine/geometry/mutations"
export CE_GEOMETRY_PROVIDERS="$(cd .. && pwd)"
mkdir -p "$TMPDIR"
for name in "$@"; do
    [[ $name == env_ops || $name == root || $name == inspector ]] || exit 2
    rm -f "$TMPDIR/$name.tsv"
    kmutate "$name.lsrk" --root . --out "$TMPDIR/$name.tsv" \
        --run "if [ -n \"\${LANE_ROOT:-}\" ]; then . \"\$LANE_ROOT/lane-env.sh\"; fi; python3 -B oracle/layout.py $name" || {
        status=$?
        if [[ $status != 1 || ! -s $TMPDIR/$name.tsv ]] || ! grep -q $'\tSURVIVED\t' "$TMPDIR/$name.tsv"; then
            exit "$status"
        fi
    }
done
