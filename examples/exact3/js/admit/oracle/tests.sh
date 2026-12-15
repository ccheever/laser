set -euo pipefail
cd "$JA_ROOT"
source "$JA_ROOT/oracle/join.sh"
cat "$TMPDIR/admit.lsrk" predicates.lsrk guards_test.lsrk lex_test.lsrk analysis_test.lsrk matrix_helpers.lsrk matrix.lsrk > "$TMPDIR/suite.lsrk"
cd "$TMPDIR"
"$LASER" test suite.lsrk
