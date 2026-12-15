#!/bin/bash
source /Users/ccheever/k-port/lanes/crypto/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/trust"
shared=../data/crypto/oracle
source "$shared/env.sh"
run_phase() {
  local log="$s/trust-$1.log"
  if ! bash "$2" >"$log" 2>&1; then cat "$log"; return 1; fi
  grep -E 'passed|LEAN |vector operations|mutation refused|verifier' "$log"
  python3 "$shared/evidence.py" trust "$1" "bash $2" "$log"
}
if [[ ${1:-} == bench ]]; then
  bash "$shared/reference.sh"
  bash oracle/run.sh bench
  exit
fi
run_phase reference "$shared/reference.sh"
run_phase build oracle/run.sh
run_phase mutate oracle/mutate.sh
run_phase integrate oracle/integrate.sh
