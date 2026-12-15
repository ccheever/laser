#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
export TMPDIR="${CARGO_TARGET_DIR:?}/aim"
mkdir -p "$TMPDIR"
if [ "$#" -eq 0 ]; then
  set -- export.lsrk build.lsrk storage.lsrk scene_bridge.lsrk session.lsrk entries.lsrk owner.lsrk
fi
for file in "$@"; do
  export AIM_MODE=replay
  if [ "$file" = owner.lsrk ]; then export AIM_MODE=owner; fi
  status=0
  kmutate "$file" --root . --max 40 --jobs 1 --timeout 45 --out "$TMPDIR/$file.tsv" --run 'if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; ./check.sh "$AIM_MODE"' || status=$?
  if [ "$status" != 0 ]; then
    [ "$file" = storage.lsrk ] && [ "$status" = 1 ] || exit "$status"
  fi
done
if [ "$#" -eq 7 ]; then python3 oracle/audit.py "$TMPDIR"; fi
