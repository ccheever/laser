#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -euo pipefail
if [[ -n ${KMUTATE_ROOT:-} ]]; then
  cat "$WALK_BASE" binds.lsrk walk.lsrk spans.lsrk oracle/span_tests.lsrk oracle/locations.lsrk "$WALK_REPLAY" > mutated.lsrk
  source oracle/fast.sh mutated.lsrk
  exit
fi
group=$PWD
run=$(mktemp -d "$CARGO_TARGET_DIR/walk/fault.XXXXXXXX")
export WALK_BASE="$run/base.lsrk" WALK_REPLAY="$run/locations.lsrk"
cp oracle/locations.txt "$run"
(cd "$run"; source "$group/oracle/join.sh"; python3 -B "$group/oracle/locations.py" > locations.lsrk)
echo "$run"
kmutate spans.lsrk --root . --run 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; bash oracle/span_mutate.sh' --out "$run/spans.lsrk.tsv"
