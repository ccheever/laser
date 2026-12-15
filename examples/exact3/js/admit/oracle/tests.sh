source /Users/ccheever/k-port/lanes/js-admit/lane-env.sh
set -eu
source "$LANE_ROOT/laser/examples/exact3/js/admit/oracle/join.sh"
cat "$TMPDIR/admit.lsrk" predicates.lsrk lex_test.lsrk analysis_test.lsrk matrix_helpers.lsrk matrix.lsrk > "$TMPDIR/suite.lsrk"
cd "$TMPDIR"
"$LASER" test suite.lsrk
