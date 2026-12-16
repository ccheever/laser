#!/usr/bin/env bash
# From the group root. A copy always uses its own K, tests and vectors.
set -euo pipefail
export PYTHONDONTWRITEBYTECODE=1
export CARGO_PROFILE_RELEASE_LTO=false
export HISTORY_CORE="$(cd .. && pwd -P)"
export TMPDIR="$CARGO_TARGET_DIR"
mkdir -p "$TMPDIR"
out=$(mktemp -d "$TMPDIR/history-sweep.XXXXXXXX")
echo "$out"
python3 oracle/pilot.py build
python3 oracle/pilot.py
if [[ $# == 0 ]]; then
    set -- control.lsrk delivery.lsrk types.lsrk checkpoints.lsrk sim.lsrk loaded.lsrk physics.lsrk arguments.lsrk retries.lsrk resources.lsrk dispatch.lsrk sections.lsrk hooks.lsrk interruptions.lsrk versions.lsrk fragments.lsrk incoming.lsrk mailbox.lsrk initial.lsrk retained.lsrk session.lsrk publication.lsrk directory.lsrk metadata.lsrk
fi
for f in "$@"; do
    kmutate "$f" --root . --jobs "${HISTORY_SWEEP_JOBS:-1}" --max 5000 --seed 1 --out "$out/$f.tsv" \
        --run 'python3 oracle/pilot.py' || [[ $? == 1 ]]
done
python3 - "$out" "$@" <<'PY'
from collections import Counter
import csv
from pathlib import Path
import sys

def rows(path):
    with open(path) as src:
        yield from csv.DictReader(src, delimiter='\t')

def key(r):
    return tuple(r[k] for k in ('file', 'line', 'was', 'became'))

names = sys.argv[2:]
known = Counter(key(r) for r in rows('mutation-survivors.tsv') if r['file'] in names and r['reason'])
found = Counter()
for name in names:
    report = list(rows(Path(sys.argv[1]) / (name + '.tsv')))
    if not report or any(r['result'] not in ('refused', 'SURVIVED') for r in report):
        sys.exit('Incomplete sweep or timeout for ' + name)
    found.update(key(r) for r in report if r['result'] == 'SURVIVED')
if found != known:
    sys.exit(f'Unexpected survivors {found-known}, stale explanations {known-found}')
print(sum(found.values()), 'documented survivors')
PY
python3 oracle/sweep_receipt.py "$out" "$@"
