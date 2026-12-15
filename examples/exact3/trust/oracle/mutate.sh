source /Users/ccheever/k-port/lanes/crypto/lane-env.sh
here="$LANE_ROOT/laser/examples/exact3/trust"
shared="$here/../data/crypto/oracle"
source "$shared/env.sh"
cd "$s"
while IFS='|' read -r test old new; do
  python3 - "$here" "$test" "$old" "$new" <<'PY'
import sys
from pathlib import Path
here,test,old,new=sys.argv[1:]
s=Path("trust.lsrk").read_text()
assert old in s, old
s=s.replace(old,new,1)
if test!='private':
    s+=Path(here,"oracle/replay.lsrk").read_text()
    vectors=Path('verifytests.lsrk').read_text().splitlines(True)
    at=next(i for i,line in enumerate(vectors) if line.startswith('pub fn test_trust_'+test+'('))
    s+=''.join(vectors[at:at+3])
Path("tmut.lsrk").write_text(s)
PY
  bash "$shared/join.sh" "$s/tmut" </dev/null
  if "$LASER" test tmut.lsr >tmut.log 2>&1 </dev/null; then echo "survived $old"; exit 1; fi
  grep -q 'FAIL test_trust_' tmut.log || { tail -12 tmut.log; exit 1; }
  echo "mutation refused $old"
done <"$here/oracle/mutations.txt"
