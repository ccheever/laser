set -euo pipefail
cd "$JA_ROOT"
source "$JA_ROOT/oracle/join.sh"
python3 oracle/replay.py
cmp "$TMPDIR/vectors.lsrk" oracle/vectors.lsrk
cat "$TMPDIR/admit.lsrk" oracle/vectors.lsrk > "$TMPDIR/replay.lsrk"
cd "$TMPDIR"
"$LASER" test replay.lsrk
