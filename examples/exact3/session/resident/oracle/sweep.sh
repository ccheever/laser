#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
export RESIDENT_SESSION="$(cd .. && pwd)"
export TMPDIR="$CARGO_TARGET_DIR/resident-tmp"
mkdir -p "$TMPDIR" mutations
export PYTHONDONTWRITEBYTECODE=1
work=$(mktemp -d "$TMPDIR/resident.XXXXXX")
trap 'rm -rf "$work"' EXIT
cp -R . "$work/"
status=0
for file in "${@:?supply changed implementation files}"; do
    kmutate "$work/$file" --root "$work" --max 40 --jobs 1 \
        --fast "RESIDENT_FAST=$file python3 -B oracle/fault.py" \
        --run 'python3 -B oracle/fault.py' --out "mutations/${file%.lsrk}.tsv" || status=1
done
exit "$status"
