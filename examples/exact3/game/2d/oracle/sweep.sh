#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
export TMPDIR="$(mktemp -d "$CARGO_TARGET_DIR/g2.sweep.XXXXXXXX")"
echo "Tables in $TMPDIR"
status=0
while read -r name; do
    export G2_MODULE="$name.lsrk"
    kmutate "$G2_MODULE" --root . --jobs 2 --timeout 60 --out "$TMPDIR/$name.tsv" \
        --run 'if [ -n "$BASH_ENV" ]; then . "$BASH_ENV"; fi; ./check.sh mutant' || status=1
done < modules
exit "$status"
