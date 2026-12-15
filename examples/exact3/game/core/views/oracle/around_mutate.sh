# Run from Views. The sibling providers stay fixed in every mutant.
set -euo pipefail
export PRELUDE="$(mktemp "$TMPDIR/around-prelude.XXXXXXXX")"
cat ../types.lsrk > "$PRELUDE"
sed -n '/^record GcHistoryFrame:/,/^[[:space:]]*return GcHistoryFrame(/p' ../history/control.lsrk >> "$PRELUDE"
kmutate around.lsrk --root "$PWD" --run 'bash -c "if [[ -f \$LANE_ROOT/lane-env.sh ]]; then source \$LANE_ROOT/lane-env.sh; fi; source oracle/around_test.sh"' --max 200 --jobs 1 --out "$TMPDIR/around-final.tsv"
