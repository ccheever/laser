#!/usr/bin/env bash
# Run with the lane environment already sourced. kmutate sets its own cwd
# for each baseline and fault. No oracle workspace is needed in the copy.
set -eu
cd "$(dirname "$0")/.."
ulimit -c 0
export PYTHONDONTWRITEBYTECODE=1 PYTHONOPTIMIZE=0
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$(mktemp -d)}"
export TMPDIR="$CARGO_TARGET_DIR/fetch/mutation"
mkdir -p "$TMPDIR"
all=0
if [ "$#" -eq 0 ]; then
    all=1
    set -- bound fields types paged select listed library request failure url link
fi
status=0
for name in "$@"; do
    destination=$(mktemp -d "$TMPDIR/$name.XXXXXX")
    kmutate "$name.lsrk" --root . --run "python3 oracle/sweep.py $name" \
        --jobs 2 --out "$destination/report.tsv" || status=1
    test -s "$destination/report.tsv"
    mv "$destination/report.tsv" "$TMPDIR/$name.tsv"
    rmdir "$destination"
done
if [ "$all" -eq 1 ]; then
    exec python3 oracle/record.py "$TMPDIR"
fi
exit "$status"
