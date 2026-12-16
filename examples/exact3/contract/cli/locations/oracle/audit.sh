#!/usr/bin/env bash
set -eu
if [ -n "${LANE_ROOT:-}" ]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
# kmutate makes a fresh copy of this group without its siblings.
export LOC_SHARED_ROOT="$(cd .. && pwd)"
export TMPDIR="$CARGO_TARGET_DIR/locations"
mkdir -p "$TMPDIR"
full=0
if [ "$#" -eq 0 ]; then full=1; set -- digest.lsrk map/*.lsrk queries/*.lsrk support/loc_store.lsrk support/loc_members.lsrk; fi
failed=0
for f in "${@:-}"; do
    test -n "$f" || continue
    name=$(basename "$f" .lsrk)
    count=4
    if [ "$name" = digest ]; then count=40; fi
    reports=$(mktemp -d "$TMPDIR/loc-audit.XXXXXX")
    export LOC_INVALID="$reports/invalidated"
    rc=0
    kmutate "$f" --root . --max "${SAMPLE:-$count}" --seed 1 --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; ./check.sh replay' --out "$reports/$name.tsv" || rc=$?
    if [ ! -f "$LOC_INVALID" ] && [ "$rc" -le 1 ] && python3 oracle/audit.py "$reports/$name.tsv" "$f" "${SAMPLE:-$count}"; then
        mv "$reports/$name.tsv" "$TMPDIR/$name.tsv"
        rmdir "$reports"
    else
        failed=1
    fi
done
if [ "$full" = 1 ] && [ "$failed" = 0 ] && [ -z "${SAMPLE:-}" ]; then
    python3 oracle/audit.py
fi
exit "$failed"
