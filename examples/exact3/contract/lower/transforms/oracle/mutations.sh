#!/usr/bin/env bash
set -eu
if [[ -f ${LANE_ROOT:-}/lane-env.sh ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
export CL_LOWER="$PWD/.." RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
export TMPDIR="$CARGO_TARGET_DIR/transforms"
mkdir -p "$TMPDIR"
if [[ $# == 0 ]]; then set -- $(cat sources.txt); fi
status=0
for f in "$@"; do
  kmutate "$f" --root . --run 'if [ -f "${LANE_ROOT:-}/lane-env.sh" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutate.py' --max "${KMUTATE_MAX:-4}" --out "$TMPDIR/$f.tsv" || status=1
done
exit $status
