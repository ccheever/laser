#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -eu
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/snapshot"
export CE_TYPES="$(cd .. && pwd)/types.lsrk"
mkdir -p "$TMPDIR"
jobs=${SNAPSHOT_MUTATION_JOBS:-1}
case "$jobs" in 1|2) ;; *) echo 'Use one or two jobs' >&2; exit 2;; esac
prefix='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi;'
for part in "$@"; do
    rm -f "$TMPDIR/$part.tsv"
    kmutate "$part.lsrk" --root . --max 40 --jobs "$jobs" \
        --fast "$prefix ./check.sh fast $part" \
        --run "$prefix ./check.sh test $part" \
        --out "$TMPDIR/$part.tsv" || test -s "$TMPDIR/$part.tsv"
done
python3 -B oracle/report_mutations.py "$@"
