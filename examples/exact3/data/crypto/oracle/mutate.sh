source /Users/ccheever/k-port/lanes/crypto/lane-env.sh
here="$LANE_ROOT/laser/examples/exact3/data/crypto"
source "$here/oracle/env.sh"
cd "$s"
mutate() {
  sed "$1" crypto.lsrk >mut.lsrk
  bash "$here/oracle/join.sh" "$s/mut"
  if "$LASER" test mut.lsr >mut.log 2>&1; then exit 1; fi
  grep -q 'FAIL test_crypto_' mut.log
  echo "mutation refused $1"
}
mutate 's/(x\&63)|128/(x\&63)|64/'
mutate 's/(x\&15)|64/(x\&15)|32/'
mutate 's/n: 7)/n: 6)/'
mutate 's/state\[12\]+%1/state[12]+%2/'
mutate 's/nonce\[i\]=label\[i\]/nonce[i]=0/'
mutate 's/sha256_digest(msg: data)/sha256_digest(msg: b"")/'
mutate 's/0xcbbb9d5dc1059ed8/0xcbbb9d5dc1059ed9/'
mutate 's/0x6a09e667f3bcc908/0x6a09e667f3bcc909/'
