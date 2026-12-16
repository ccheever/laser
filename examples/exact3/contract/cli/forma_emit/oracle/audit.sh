#!/usr/bin/env bash
set -eu
if [ -n "${LANE_ROOT:-}" ]; then
    source "$LANE_ROOT/lane-env.sh"
fi
cd "$(dirname "$0")/.."
export FE_SHARED="$(cd .. && pwd)"
export TMPDIR="$CARGO_TARGET_DIR/emit-audit"
mkdir -p "$TMPDIR"
ulimit -t 90
file=${1:?choose one changed implementation file without .lsrk}
case "$file" in
    export|commit) group=export ;;
    sort|walk|sources|plan|parts) group=plan ;;
    names) group=names ;;
    generate|admit|writer|projection) group=generate ;;
    import|arguments) group=$file ;;
    css|markers|cascade|cascade_rows|wire) group=css ;;
    app_design|admission) group=seams ;;
    *) exit 2 ;;
esac
setup='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; export FE_MUTATION_WORK=fe_mutations_$$;'
if [ -f "oracle/cases/$file.lsrk" ]; then
    fast="python3 -B oracle/fast.py $file"
elif [ "$group" = names ]; then
    fast='./check.sh names'
else
    fast="./check.sh replay $group"
fi
# Unique scratch output per worker. The full stage includes the fast cases.
kmutate "$file.lsrk" --root . --seed 1 --max 40 --jobs 2 \
    --fast "$setup $fast" --run "$setup ./check.sh replay $group" \
    --out "$TMPDIR/$file.tsv"
