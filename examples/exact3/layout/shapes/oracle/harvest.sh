set -euo pipefail
python3 oracle/link.py harvest
SHAPE_CASES="$TMPDIR/cases.jsonl" "$TMPDIR/harvest"
head -32 "$TMPDIR/cases.jsonl" | cmp - oracle/fixtures.jsonl
sed -n '49,56p' "$TMPDIR/cases.jsonl" | cmp - oracle/polygons.jsonl
sed -n '60,62p' "$TMPDIR/cases.jsonl" | cmp - oracle/horizontal.jsonl
