#!/bin/sh
# Each seeded fault must fail the K replay test named beside it, or the
# private K tests when the name is `private`.
here=$(cd "$(dirname "$0")/.." && pwd -P)
shared="$here/../data/crypto/oracle"
CHECK_CRATE=trust
export CHECK_CRATE
. "$shared/env.sh"
cd "$s"
while IFS='|' read -r test old new; do
  python3 - "$here" "$test" "$old" "$new" <<'PY'
import sys
from pathlib import Path
here, test, old, new = sys.argv[1:]
# `<NL>` in a row stands for a line break, so a row can swap two lines.
old, new = old.replace("<NL>", "\n"), new.replace("<NL>", "\n")
s = Path("trust.lsrk").read_text()
assert old in s, old
s = s.replace(old, new, 1)
if test != 'private':
    s += Path(here, "oracle/replay.lsrk").read_text()
    vectors = Path('verifytests.lsrk').read_text().splitlines(True)
    at = next(i for i, line in enumerate(vectors) if line.startswith('pub fn test_trust_' + test + '('))
    s += ''.join(vectors[at:at + 3])
Path("tmut.lsrk").write_text(s)
PY
  sh "$shared/join.sh" "$s/tmut" </dev/null
  if "$LASER" test tmut.lsr >tmut.log 2>&1 </dev/null; then
    echo "survived $old"
    exit 1
  fi
  grep -q 'FAIL test_trust_' tmut.log || { tail -12 tmut.log; exit 1; }
  echo "mutation refused $old -> $new"
done <"$here/oracle/mutations.txt"
