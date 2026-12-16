#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -u
cd "$(dirname "$0")/.."
export TMPDIR="${CARGO_TARGET_DIR:?}/layout-corpus-audit/shared"
mkdir -p "$TMPDIR"
ulimit -c 0
for module in "$@"; do
    kmutate "shared/$module.lsrk" --root . --seed 1186 --jobs 1 --max "${LC_SAMPLE:-4}" \
        --run "source \"\$LANE_ROOT/lane-env.sh\" && LC_GATE_SLOT=mutant-$module ./shared/check.sh replay $module" \
        --out "$TMPDIR/$module.tsv"
done
