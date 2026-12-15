#!/usr/bin/env bash
set -u
cd "$(dirname "$0")/.."
export CP_SCHEMA="$(realpath ../types.lsrk)"
export TMPDIR="$CARGO_TARGET_DIR"
rc=0
for f in "$@"; do
  kmutate "$f.lsrk" --root . --run "python3 -B oracle/mutate.py $f" --max "${MUTATIONS:-6}" --out "$CARGO_TARGET_DIR/$f.tsv" || rc=1
done
exit "$rc"
