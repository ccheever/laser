#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -u
cd "$(dirname "$0")/.."
name=$1
shift
export TMPDIR="$CARGO_TARGET_DIR/layout-corpus-audit/$name"
mkdir -p "$TMPDIR"
status=0
for m in "$@"; do
    kmutate "$name/$m.lsrk" --root . --max "${LC_SAMPLE:-8}" --jobs 1 --seed 1186 \
        --run "source \"\$LANE_ROOT/lane-env.sh\" && PYTHONPATH=oracle RUST_TREE=\"\$LANE_ROOT/rust\" python3 -B $name/oracle/run.py replay" \
        --out "$TMPDIR/$m.tsv" || status=$?
done
exit "$status"
