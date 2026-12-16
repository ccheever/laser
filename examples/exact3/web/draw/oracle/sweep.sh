#!/usr/bin/env bash
# Mutation sweep: kmutate each implementation file named on the command line
# (default: every file in `order`) against the full replay of the committed
# vectors and private tests. Results go to $SWEEP_OUT/<file>.tsv.
set -euo pipefail
cd "$(dirname "$0")/.."
: "${LASER:?}" "${K_PIN:?}" "${SWEEP_OUT:?}"
mkdir -p "$SWEEP_OUT"
export DRAW_BASE DRAW_TYPES DRAW_SHARED
DRAW_SHARED=$(cd ../shared && pwd -P)
DRAW_BASE=$(cd ../../base/snapshot && pwd -P)
DRAW_TYPES=$(cd .. && pwd -P)/types.lsrk
files=("$@")
[ ${#files[@]} -gt 0 ] || mapfile -t files < order
for f in "${files[@]}"; do
	kmutate "$f" --root . --run './check.sh replay' --jobs "${SWEEP_JOBS:-3}" --max "${SWEEP_MAX:-40}" --out "$SWEEP_OUT/${f%.lsrk}.tsv" || true
	echo "$f $K_PIN" >> "$SWEEP_OUT/pins"
done
