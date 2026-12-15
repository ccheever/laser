#!/bin/sh
set -eu
export TMPDIR="$CARGO_TARGET_DIR/account_origin/"
mkdir -p "$TMPDIR"
for file in "$@"; do
    cmd="python3 -B oracle/focused.py $file"
    out="$TMPDIR/$file.tsv"
    rm -f "$out"
    # kmutate exits nonzero on a survivor. Require a complete report
    # and let audit.py check each surviving site against the ledger.
    kmutate "$file.lsrk" --root . --run "$cmd" --max 40 --jobs 2 --seed 417 --out "$out" > "$out.log" 2>&1 || test -s "$out"
    cat "$out.log"
    python3 -B - "$out" <<'PY'
import csv, re, sys
from pathlib import Path
path=Path(sys.argv[1])
result=re.search(r'(\d+) seeded, (\d+) refused, 0 timed out, (\d+) SURVIVED',Path(str(path)+'.log').read_text())
assert result, path
with path.open() as f: rows=list(csv.DictReader(f,delimiter='\t'))
assert tuple(map(int,result.groups()))==(len(rows),sum(r['result']=='refused' for r in rows),sum(r['result']=='SURVIVED' for r in rows))
PY
done
