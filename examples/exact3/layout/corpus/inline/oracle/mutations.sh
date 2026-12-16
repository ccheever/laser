#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -u
cd "$(dirname "$0")/../.."
export TMPDIR="$CARGO_TARGET_DIR/layout-corpus-inline/audit"
mkdir -p "$TMPDIR"
ulimit -c 0
for module in "$@"; do
    runner=mutant
    case "$module" in
        compare|jobs|seeds) runner=flow_mutant ;;
        selector) runner=selector ;;
    esac
    env='source "$LANE_ROOT/lane-env.sh"'
    kmutate "inline/$module.lsrk" --root . --max 12 --jobs 1 --seed 1186 \
        --fast "$env && cd inline && python3 -B oracle/$runner.py $module" \
        --run "$env && LC_GATE_SLOT=audit-$module ./inline/check.sh replay" \
        --out "$TMPDIR/$module.tsv"
done
