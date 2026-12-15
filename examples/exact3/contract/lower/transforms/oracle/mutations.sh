#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
export CL_LOWER="$PWD/.."
export TMPDIR="${CARGO_TARGET_DIR:?}/transforms/mutations"
mkdir -p "$TMPDIR"
if [[ $# == 0 ]]; then set -- $(cat sources.txt); fi
status=0
for f in "$@"; do
  kmutate "$f" --root . --run 'if [ -n "${KMUTATE_ENV:-}" ]; then . "$KMUTATE_ENV"; fi; export CARGO_TARGET_DIR="$KMUTATE_ROOT/build"; python3 -B oracle/mutate.py' --seed "${KMUTATE_SEED:-1}" --max "${KMUTATE_MAX:-4}" --out "$TMPDIR/$f.tsv" || status=1
done
exit $status
