"""Validate new sweeps and carry forward transcripts for unchanged parts."""
import csv
import os
import sys
from pathlib import Path

work = Path(os.environ['TMPDIR'])
parts = sys.argv[1:]
allowed = {(r['file'], r['line'], r['was'], r['became'])
           for r in csv.DictReader(open('mutation-survivors.tsv'), delimiter='\t') if r['reason']}
results = [r for r in csv.DictReader(open('oracle/mutation-results.tsv'), delimiter='\t')
           if Path(r['file']).stem not in parts]
for part in parts:
    path = work / (part + '.tsv')
    rows = list(csv.DictReader(path.open(), delimiter='\t'))
    assert len(rows) == 40, path
    for r in rows:
        del r['seconds']
        results.append(r)
files = {}
for r in results:
    source = files.setdefault(r['file'], Path(r['file']).read_text().splitlines())
    assert source[int(r['line'])-1].strip() == r['source'].strip(), r
    if r['result'] != 'refused':
        assert r['result']=='SURVIVED' and (r['file'],r['line'],r['was'],r['became']) in allowed, r
with open(work/'mutation-results.tsv','w') as f:
    output=csv.DictWriter(f,fieldnames=results[0].keys(),delimiter='\t',lineterminator='\n')
    output.writeheader()
    output.writerows(results)
print('kmutate',len(results),'seeded,',sum(r['result']=='refused' for r in results),'refused')
import check
import sweeps
sweeps.refresh(check,work,parts)
