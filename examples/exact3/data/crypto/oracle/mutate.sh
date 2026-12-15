source /Users/ccheever/k-port/lanes/crypto/lane-env.sh
source "$LANE_ROOT/laser/examples/exact3/data/crypto/oracle/env.sh"
cd "$s"
sed 's/(x\&63)|128/(x\&63)|64/' crypto.lsrk >mut.lsrk
if "$LASER" test mut.lsrk >mut.log 2>&1; then exit 1; fi
grep 'FAIL test_crypto_uuid' mut.log
