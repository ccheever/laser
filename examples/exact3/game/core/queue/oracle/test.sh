set -euo pipefail
cd "$TMPDIR"
cat queue.lsrk "$Q/oracle/replay.lsrk" >tests.lsrk
cat "$Q/oracle/private.lsrk" >>tests.lsrk
python3 "$Q/oracle/replay.py" | python3 -c 'import sys
for line in sys.stdin:
    print("\t"*(len(line)-len(line.lstrip(" ")))+line.lstrip(" "),end="")' >>tests.lsrk
"$LASER" test tests.lsrk >tests.log 2>&1 || { tail -40 tests.log; exit 1; }
cat tests.log
