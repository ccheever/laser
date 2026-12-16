#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -u
cd "$(dirname "$0")/.."
export TMPDIR="${CARGO_TARGET_DIR:?}/layout-corpus-audit/shared"
mkdir -p "$TMPDIR"
ulimit -c 0
env='source "$LANE_ROOT/lane-env.sh"'
limit=${LC_SAMPLE:-4}
[[ $limit =~ ^[1-9][0-9]?$ ]] && (( limit <= 40 )) || { echo 'LC_SAMPLE must be 1..40' >&2; exit 2; }
for module in "$@"; do
    kmutate "shared/$module.lsrk" --root . --seed 1186 --jobs 1 --max "$limit" \
        --fast "$env && LC_GATE_SLOT=mutant-$module ./shared/check.sh replay $module" \
        --run "$env && LC_GATE_SLOT=mutant-$module ./shared/check.sh" \
        --out "$TMPDIR/$module.tsv"
done
