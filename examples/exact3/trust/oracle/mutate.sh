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
mutate 's/if count==0: return 10/if count==0: return 0/'
mutate 's/if s.len>limit: return 1/if s.len>limit: return 2/'
mutate 's/if not validate_utf8_range(bytes: s,start: 0,end: s.len): return 2/if not validate_utf8_range(bytes: s,start: 0,end: s.len): return 3/'
mutate 's/if x>1844674407370955161/if x>=1844674407370955161/'
mutate 's/name: b"\\x0atargets_sequence "/name: b"\\x0atarget_sequence "/'
