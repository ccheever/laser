#!/bin/bash
source /Users/ccheever/k-port/lanes/crypto/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/data/crypto"
source oracle/env.sh
run_phase() {
  local log="$s/crypto-$1.log"
  if ! bash "$2" >"$log" 2>&1; then cat "$log"; return 1; fi
  grep -E 'passed|LEAN |vector operations|mutation refused' "$log"
  python3 oracle/evidence.py crypto "$1" "bash $2" "$log"
}
if [[ ${1:-} == bench ]]; then
  bash oracle/reference.sh
  bash oracle/run.sh
  python3 oracle/pairs.py "$s/crypto-check"
  exit
fi
run_phase reference oracle/reference.sh
run_phase build oracle/run.sh
run_phase mutate oracle/mutate.sh
run_phase integrate oracle/integrate.sh
