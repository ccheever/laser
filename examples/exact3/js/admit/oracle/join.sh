set -euo pipefail
cd "$JA_ROOT"
expand -t 2 vendor/base/text.lsrk > "$TMPDIR/admit.lsrk"
cat records.lsrk report.lsrk unicode.lsrk text.lsrk words.lsrk tokens.lsrk number.lsrk lex.lsrk analysis.lsrk output.lsrk context.lsrk policy.lsrk lib.lsrk >> "$TMPDIR/admit.lsrk"
