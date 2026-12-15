#!/bin/sh
# Rebuilds and reruns every check of this crate and writes evidence.json from
# what ran. Each stage has a time limit (EXACT3_STAGE_LIMIT seconds).
cd "$(dirname "$0")"
CHECK_CRATE=trust
export CHECK_CRATE
shared=../data/crypto/oracle
. "$shared/env.sh"
stage_limit=${EXACT3_STAGE_LIMIT:-2400}
run_phase() {
  log="$s/trust-$1.log"
  if ! limit "$stage_limit" sh "$2" >"$log" 2>&1; then
    cat "$log"
    echo "stage $1 failed" >&2
    exit 1
  fi
  grep -E 'passed|LEAN |vector operations|mutation refused|verifier|generated metadata sets|matched Rust on|public 2\^32|reached through' "$log" || true
  python3 "$shared/evidence.py" trust "$1" "sh $2" "$log"
}
if [ "${1:-}" = bench ]; then
  sh "$shared/reference.sh"
  sh oracle/run.sh bench
  exit
fi
run_phase reference ../data/crypto/oracle/reference.sh
run_phase build oracle/run.sh
run_phase mutate oracle/mutate.sh
run_phase integrate oracle/integrate.sh
