set -euo pipefail
cd "$TMPDIR"
cat queue.lsrk "$Q/oracle/replay.lsrk" >tests.lsrk
cat "$Q/oracle/private.lsrk" >>tests.lsrk
python3 "$Q/oracle/replay.py" | sed -E 's@^  @\t\t@;s@^ @\t@' >>tests.lsrk
"$LASER" test tests.lsrk >tests.log 2>&1 || { tail -40 tests.log; exit 1; }
cat tests.log
