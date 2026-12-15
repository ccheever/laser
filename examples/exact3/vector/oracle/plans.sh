# Sourced by check.sh from the pinned Rust workspace.
cargo test --locked --offline --release -p exact-vector --test lowering --no-run --message-format=json > "$work/lower.jsonl"
mapfile -t libs < <(python3 - "$work/lower.jsonl" <<'PY'
import sys,json
for line in open(sys.argv[1]):
 j=json.loads(line)
 name=j.get('target',{}).get('name')
 if name in ['contract','exact_vector','exact_plan','exact_svg_parse'] and j['reason']=='compiler-artifact':
  print('--extern')
  print(name+'='+next(p for p in j['filenames'] if p.endswith('.rlib')))
PY
)
rustc --edition 2021 -A dead_code -C opt-level=0 -C lto=fat "${deps[@]:0:${#deps[@]}-2}" "${libs[@]}" "$src/oracle/plans.rs" -o "$work/plans"
"$work/plans" >> "$work/vectors.tsv"
