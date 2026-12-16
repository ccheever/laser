#!/usr/bin/env bash
set -euo pipefail
export PAGES_SHARED="$(cd .. && pwd)/types.lsrk"
export PAGES_OWNERS="$(cd ../.. && pwd)"
export PAGES_SNAPSHOTS="$PAGES_OWNERS/base/snapshot"
if (( $# == 0 )); then echo 'Supply the changed K files' >&2; exit 2; fi
command='if [ -n "$PAGES_ENV" ]; then . "$PAGES_ENV"; fi; export TMPDIR="$KMUTATE_ROOT/worker"; mkdir -p "$TMPDIR"; python3 -B oracle/mutant.py'
for f in "$@"; do
    export PAGES_MUTATED="$f"
    rc=0
    kmutate "$f" --root . --fast "$command \"\$PAGES_MUTATED\"" --run "$command" \
        --jobs 2 --max 40 --timeout 600 --out "$TMPDIR/$f.tsv" || rc=$?
    python3 -B oracle/mutations.py "$f" 40 "$rc"
done
