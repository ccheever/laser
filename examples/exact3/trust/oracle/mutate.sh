source /Users/ccheever/k-port/lanes/crypto/lane-env.sh
here="$LANE_ROOT/laser/examples/exact3/trust"
shared="$here/../data/crypto/oracle"
source "$shared/env.sh"
cd "$s"
mutate() {
  sed "$1" trust.lsrk >tmut.lsrk
  bash "$shared/join.sh" "$s/tmut"
  if "$LASER" test tmut.lsr >tmut.log 2>&1; then exit 1; fi
  grep 'FAIL test_trust_' tmut.log
}
mutate 's/n>65535/n>65536/'
mutate 's/if gap: return false/if gap: return true/'
mutate 's/if not allow: return false/if not allow: return true/'
mutate 's/q: 120)/q: 60)/'
