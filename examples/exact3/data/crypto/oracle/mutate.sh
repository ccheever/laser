#!/bin/sh
# Each seeded fault must fail the K replay.
here=$(cd "$(dirname "$0")/.." && pwd -P)
shared="$here/oracle"
CHECK_CRATE=crypto
export CHECK_CRATE
. "$shared/env.sh"
cd "$s"
while IFS= read -r row; do
  python3 - "$row" <<'PY'
import sys
from pathlib import Path
old, new = sys.argv[1].split(" => ")
s = Path("crypto.lsrk").read_text()
assert old in s, old
Path("mut.lsrk").write_text(s.replace(old, new, 1))
PY
  sh "$here/oracle/join.sh" "$s/mut" </dev/null
  if "$LASER" test mut.lsr >mut.log 2>&1 </dev/null; then
    echo "survived $row"
    exit 1
  fi
  grep -q 'FAIL test_crypto_' mut.log || { tail -12 mut.log; exit 1; }
  echo "mutation refused $row"
done <"$here/oracle/mutations.txt"
