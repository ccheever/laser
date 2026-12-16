#!/usr/bin/env bash
set -u
export POLICY_TYPES="$PWD/../types.lsrk"
export TMPDIR="$CARGO_TARGET_DIR/policy/tmp"
status=0
for f in "$@"; do
  kmutate "$f.lsrk" --root . --run 'bash check.sh fault' --max 10 --seed 41 --jobs 1 --timeout 90 --out "oracle/sweep/$f.tsv" || status=1
done
exit "$status"
