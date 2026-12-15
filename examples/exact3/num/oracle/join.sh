source /Users/ccheever/k-port/lanes/num/lane-env.sh
set -euo pipefail
cd "$LANE_ROOT/laser/examples/exact3/num"
export TMPDIR="$LANE_ROOT/scratch"
d="$TMPDIR"
cat records.lsrk decimal.lsrk writer.lsrk lib.lsrk date.lsrk digits.lsrk text.lsrk utf8.lsrk js.lsrk piece.lsrk > "$d/num.lsrk"
cat "$d/num.lsrk" tests.lsrk text_tests.lsrk js_tests.lsrk piece_tests.lsrk oracle/replay.lsrk > "$d/tests.lsrk"
