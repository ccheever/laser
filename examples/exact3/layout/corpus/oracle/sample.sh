#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -u
cd "$(dirname "$0")/.."
name=$1
shift
export TMPDIR="$CARGO_TARGET_DIR/layout-corpus-audit/$name"
mkdir -p "$TMPDIR"
env='source "$LANE_ROOT/lane-env.sh"'
limit=${LC_SAMPLE:-8}
[[ $limit =~ ^[1-9][0-9]?$ ]] && (( limit <= 40 )) || { echo 'LC_SAMPLE must be 1..40' >&2; exit 2; }
for m in "$@"; do
    kmutate "$name/$m.lsrk" --root . --max "$limit" --jobs 1 --seed 1186 \
        --fast "$env && LC_SAMPLE_MODULE=$m LC_GATE_SLOT=audit-$m ./$name/check.sh replay" \
        --run "$env && LC_GATE_SLOT=audit-$m ./$name/check.sh audit" \
        --out "$TMPDIR/$m.tsv"
done
