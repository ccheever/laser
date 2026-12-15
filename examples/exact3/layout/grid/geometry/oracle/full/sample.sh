#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/../.."
export GD_GRID="$(cd .. && pwd)" TMPDIR="$CARGO_TARGET_DIR" PYTHONDONTWRITEBYTECODE=1
sample="$(mktemp -d "$CARGO_TARGET_DIR/geometry-sample.XXXXXXXX")"
while read -r file; do
    # kmutate exits 1 on a survivor. Collect all files before auditing them.
    kmutate "$file" --root . --max 40 --jobs 2 --seed 1 --out "$sample/$file.tsv" --run 'python3 oracle/full/fault.py' || [[ $? == 1 && -s "$sample/$file.tsv" ]]
done < SOURCES
mkdir -p "$CARGO_TARGET_DIR/geometry-results/oracle/full"
awk 'FNR==1 && NR!=1 {next} {print}' "$sample"/*.lsrk.tsv > "$CARGO_TARGET_DIR/geometry-results/oracle/full/kmutate.tsv"
python3 - <<'PY'
import csv,os
from collections import Counter
from pathlib import Path
def rows(path):
    with open(path) as f:
        return list(csv.DictReader(f, delimiter='\t'))
def key(r):
    return tuple(r[k] for k in ('file','line','was','became'))
samples=rows(Path(os.environ['CARGO_TARGET_DIR'])/'geometry-results/oracle/full/kmutate.tsv')
reasons=rows('mutation-survivors.tsv')
assert Counter(r['file'] for r in samples)=={f:40 for f in Path("SOURCES").read_text().split()}
assert all(r['result'] in ('refused','SURVIVED') for r in samples)
assert Counter(map(key,reasons))==Counter(key(r) for r in samples if r['result']=='SURVIVED')
assert all(r['reason'] for r in reasons)
PY
