#!/usr/bin/env bash
set -euo pipefail
export PAGES_SHARED="$(cd .. && pwd)/types.lsrk"
export PAGES_SNAPSHOTS="$(cd ../../base/snapshot && pwd)"
max=${KMUTATE_MAX:-40}
if (( $# == 0 )); then set -- *.lsrk; fi
failed=0
for f in "$@"; do
    export PAGES_MUTATION_DIR="$TMPDIR/mutation-$f"
    mkdir -p "$PAGES_MUTATION_DIR"
    rc=0
    kmutate "$f" --root . --run 'if [ -n "$PAGES_ENV" ]; then . "$PAGES_ENV"; fi; export TMPDIR="$PAGES_MUTATION_DIR"; python3 -B oracle/check.py mutant' --max "$max" --timeout 600 --out "$TMPDIR/$f.tsv" || rc=$?
    python3 -B oracle/mutations.py "$f" "$max" "$rc" || failed=1
done
exit "$failed"
