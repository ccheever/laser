#!/bin/sh
# Rebuilds and reruns every check of this crate and writes evidence.json from
# what ran. Each stage has a time limit (EXACT3_STAGE_LIMIT seconds).
cd "$(dirname "$0")"
CHECK_CRATE=crypto
export CHECK_CRATE
shared=oracle
. oracle/env.sh
stage_limit=${EXACT3_STAGE_LIMIT:-2400}
run_phase() {
  log="$s/crypto-$1.log"
  if ! limit "$stage_limit" sh "$2" >"$log" 2>&1; then
    cat "$log"
    echo "stage $1 failed" >&2
    exit 1
  fi
  grep -E 'passed|LEAN |vector operations|mutation refused|public rows|reached through' "$log" || true
  python3 oracle/evidence.py crypto "$1" "sh $2" "$log"
}
if [ "${1:-}" = bench ]; then
  sh oracle/reference.sh
  sh oracle/run.sh
  K_LIB_DIR="$s"
  K_LIB_NAME=crypto_k
  export K_LIB_DIR K_LIB_NAME
  python3 oracle/pairs.py "$(kcheck_bin)"
  exit
fi
run_phase reference oracle/reference.sh
run_phase build oracle/run.sh
run_phase mutate oracle/mutate.sh
run_phase integrate oracle/integrate.sh
