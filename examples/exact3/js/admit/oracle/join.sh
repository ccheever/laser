source /Users/ccheever/k-port/lanes/js-admit/lane-env.sh
set -eu
export TMPDIR="$LANE_ROOT/scratch"
cd "$LANE_ROOT/laser/examples/exact3/js/admit"
expand -t 2 vendor/base/text.lsrk > "$TMPDIR/admit.lsrk"
cat records.lsrk report.lsrk unicode.lsrk text.lsrk words.lsrk tokens.lsrk number.lsrk lex.lsrk analysis.lsrk output.lsrk context.lsrk policy.lsrk lib.lsrk >> "$TMPDIR/admit.lsrk"
