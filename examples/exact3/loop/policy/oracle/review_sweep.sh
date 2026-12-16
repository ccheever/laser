#!/usr/bin/env bash
set -euo pipefail
export POLICY_TYPES="$PWD/../types.lsrk"
export TMPDIR="$CARGO_TARGET_DIR/policy/tmp"
mkdir -p "$TMPDIR" oracle/review
status=0
for f in "$@"; do
  export POLICY_SAMPLE="$f"
  kmutate "$f.lsrk" --root . --fast 'bash check.sh fast' --run 'bash check.sh fault' \
    --max 10 --seed 73 --jobs 2 --timeout 180 --out "oracle/review/$f.tsv" || status=1
done
exit "$status"
