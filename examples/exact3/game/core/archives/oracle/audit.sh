#!/bin/bash
set -euo pipefail
export AR_BASE="$1"
export TMPDIR="$CARGO_TARGET_DIR"
while read -r f; do
    echo "$f"
    export FILE="$f"
    rc=0
    kmutate "$f" --root . --run 'bash oracle/mutant.sh "$AR_BASE"' --max "${MUTATIONS:-6}" --out "$2/$f.tsv" || rc=$?
    python3 - "$2/$f.tsv" "$rc" <<'PY'
import csv, sys
def faults(path):
    with open(path) as f:
        return list(csv.DictReader(f, delimiter='\t'))
def key(r):
    return tuple(r[field] for field in ('file','line','was','became'))
allowed = {key(r) for r in faults('mutation-survivors.tsv') if r['reason'].strip()}
rows = faults(sys.argv[1])
assert rows and all(r['result'] in ('refused','SURVIVED') for r in rows), sys.argv[1]
seen = {key(r) for r in rows if r['result']=='SURVIVED'}
assert int(sys.argv[2])==int(bool(seen)), sys.argv
assert not seen-allowed, seen-allowed
PY
done < join
