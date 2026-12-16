#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -euo pipefail
cd "$(dirname "$0")/.."
source oracle/env.sh
export TMPDIR="$CARGO_TARGET_DIR/core-engine/shared-mutations"
mkdir -p "$TMPDIR"
for name in "$@"; do
    [[ $name =~ ^[a-z_]+$ && -f shared/$name.lsrk ]] || exit 2
    rm -f "$TMPDIR/$name.tsv"
    python3 -B oracle/shared_sweeps.py start "$name"
    kmutate "shared/$name.lsrk" --root . --max 40 --jobs 1 --out "$TMPDIR/$name.tsv" \
        --fast "if [ -n \"\${LANE_ROOT:-}\" ]; then . \"\$LANE_ROOT/lane-env.sh\"; fi; python3 -B oracle/shared.py $name --fast" \
        --run "if [ -n \"\${LANE_ROOT:-}\" ]; then . \"\$LANE_ROOT/lane-env.sh\"; fi; python3 -B oracle/shared.py $name" || {
        status=$?
        if [[ $status != 1 || ! -s $TMPDIR/$name.tsv ]] || ! grep -q $'\tSURVIVED\t' "$TMPDIR/$name.tsv"; then
            exit "$status"
        fi
    }
    python3 -B oracle/shared_sweeps.py finish "$name"
done
python3 -B oracle/mutation.py --audit "$@"
