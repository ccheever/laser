"""Validate the latest per-file kmutate samples and every equivalent edit."""
from collections import Counter
import csv
import hashlib
import json
import os
from pathlib import Path
import sys
import shutil

oracle = Path(__file__).resolve().parent
src = oracle.parent
root = src.parent
out = Path(os.environ['CARGO_TARGET_DIR'])/'xtc/storage/sweep'
sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
stems = [s for s in (src/'order').read_text().split() if not s.startswith('vendor/')]
refreshed = sys.argv[1:] or stems
assert set(refreshed)<=set(stems)
fields = ['file','line','was','became']
def fault(row):
    return tuple(row[k] for k in fields)

with (src/'mutation-survivors.tsv').open() as f:
    reasons = {fault(r):r['reason'] for r in csv.DictReader(f,delimiter='\t')}
seen = set()
rows = []
counts = Counter()
for stem in stems:
    table = out/(stem+'.tsv')
    raw = table.read_text().splitlines()
    if not rows: rows.append(raw[0])
    assert raw[0]==rows[0] and len(raw)==7
    code = (src/(stem+'.lsrk')).read_text().splitlines()
    for r in csv.DictReader(raw,delimiter='\t'):
        assert r['file']=='storage/'+stem+'.lsrk'
        assert r['source'].strip()==code[int(r['line'])-1].strip(),r
        assert r['result'] in ('refused','SURVIVED')
        if r['result']=='SURVIVED':
            assert reasons.get(fault(r)),r
            seen.add(fault(r))
        counts[r['result']]+=1
    rows.extend(raw[1:])
assert seen<=set(reasons)
files = [src/'order',src/'check.sh',root/'types.lsrk',root/'shared/lease.lsrk',
         root/'shared/paths/paths.lsrk',root/'shared/places/xtc_places.lsrk',
         root/'shared/parent/xtc_parent.lsrk',root/'shared/index/xtc_index.lsrk',
         root/'shared/complete/xtc_complete.lsrk',oracle/'graph.py',
         root/'oracle/source.py',oracle/'check.py',oracle/'vectors.jsonl',
         oracle/'replay.lsrk',oracle/'edges.lsrk',src/'mutation-survivors.tsv',
         *sorted(src.rglob('*.lsrk')),*sorted((root/'vendor/base').glob('*.lsrk'))]
result = oracle/'mutation-sweep.tsv'
result.write_text('\n'.join(rows)+'\n')
report = dict(compiler=os.environ['K_PIN'], implementations=len(stems),
              refreshed=refreshed, retained=[s for s in stems if s not in refreshed],
              commands=['./oracle/sweep.sh '+' '.join(refreshed),
                        'python3 oracle/collect_sweep.py '+' '.join(refreshed)],
              tool=sha(Path(shutil.which('kmutate'))), results=dict(counts),
              output_sha256=sha(result), current_graph={str(p.relative_to(root)):sha(p) for p in files})
(oracle/'sweep.json').write_text(json.dumps(report,sort_keys=True,indent=2)+'\n')
print(counts)
