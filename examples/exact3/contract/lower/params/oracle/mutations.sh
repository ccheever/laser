#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
cd "$(dirname "$0")/.."
export CL_LEAD="$(cd .. && pwd)"
export TMPDIR="$CARGO_TARGET_DIR/cl_params"
mkdir -p "$TMPDIR"
if [[ $# == 0 ]]; then set -- params text rewrite motion var_tokens scale resolve uses declared tokens index entries columns shown owners refusal; fi
failed=0
for f in "$@"; do
  kmutate "$f.lsrk" --root . --run 'if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutate.py' --seed 1245 --max 4 --jobs 1 --out "$TMPDIR/$f.tsv" || failed=1
done
exit "$failed"
