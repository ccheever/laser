# Sourced by check.sh. Reuse the pinned dev-dependency for metadata.
export CARGO=$(command -v cargo)
python3 "$src/oracle/boundaries.py"
serde=$(python3 - "$work/lower.jsonl" <<'PY'
import sys,json
for line in reversed(open(sys.argv[1]).readlines()):
 j=json.loads(line)
 if j.get("target",{}).get("name")=="serde_json" and j['profile']['opt_level']=='3' and j["reason"]=="compiler-artifact":
  print(next(f for f in j["filenames"] if f.endswith(".rlib")))
  break
PY
)
rustc --edition 2021 -C opt-level=0 -C lto=fat --extern "serde_json=$serde" "${deps[@]}" "$src/oracle/boundaries.rs" -o "$work/boundaries"
"$work/boundaries" > "$work/boundaries.tsv"
cat "$work/boundaries.tsv" >> "$work/vectors.tsv"
