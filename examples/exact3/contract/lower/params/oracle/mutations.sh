#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CL_LEAD="$(cd .. && pwd)"
export TMPDIR="$CARGO_TARGET_DIR/cl_params_mutations"
mkdir -p "$TMPDIR"
if [[ $# == 0 ]]; then set -- $(sed '/^vendor/d; s/\.lsrk$//' sources.txt); fi
failed=0
for f in "$@"; do
  kmutate "$f.lsrk" --root . --run 'if [ -n "${CL_ENV:-}" ]; then . "$CL_ENV"; fi; python3 -B oracle/mutate.py' \
    --seed 1245 --max 40 --jobs "${CL_JOBS:-1}" --timeout "${CL_TIMEOUT:-15}" --out "$TMPDIR/$f.tsv" || failed=1
  test -s "$TMPDIR/$f.tsv" || exit 2
done
exit "$failed"
