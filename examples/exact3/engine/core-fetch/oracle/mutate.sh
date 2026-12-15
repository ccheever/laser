#!/usr/bin/env bash
# Run with the lane environment already sourced. kmutate sets its own cwd
# for each baseline and fault. No oracle workspace is needed in the copy.
set -eu
cd "$(dirname "$0")/.."
ulimit -c 0
export PYTHONDONTWRITEBYTECODE=1
export TMPDIR="$CARGO_TARGET_DIR/fetch/mutation"
mkdir -p "$TMPDIR"
if [ "$#" -eq 0 ]; then
    set -- bound fields types paged select listed library request failure url link
fi
status=0
for name in "$@"; do
    kmutate "$name.lsrk" --root . --run "python3 oracle/sweep.py $name" \
        --jobs 2 --out "$TMPDIR/$name.tsv" || status=1
done
exit "$status"
