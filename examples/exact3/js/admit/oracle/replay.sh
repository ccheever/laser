source /Users/ccheever/k-port/lanes/js-admit/lane-env.sh
set -eu
source "$LANE_ROOT/laser/examples/exact3/js/admit/oracle/join.sh"
python3 oracle/replay.py
cat "$TMPDIR/admit.lsrk" "$TMPDIR/vectors.lsrk" > "$TMPDIR/replay.lsrk"
cd "$TMPDIR"
"$LASER" test replay.lsrk
