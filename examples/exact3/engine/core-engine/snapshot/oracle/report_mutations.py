"""Check kmutate outcomes and write one stable, time-independent transcript."""
import csv
import os
import sys
from pathlib import Path

work = Path(os.environ['TMPDIR'])
parts = sys.argv[1:]
allowed = {(r['file'], r['line'], r['was'], r['became'])
           for r in csv.DictReader(open('mutation-survivors.tsv'), delimiter='\t') if r['reason']}
results = []
for part in parts:
    path = work / (part + '.tsv')
    rows = list(csv.DictReader(path.open(), delimiter='\t'))
    assert len(rows) == (40 if part in ('index','harness','code','helpers','viewport') else 8), path
    for r in rows:
        assert Path(r['file']).read_text().splitlines()[int(r['line'])-1].strip() == r['source'].strip(), r
        if r['result'] != 'refused':
            assert r['result']=='SURVIVED' and (r['file'],r['line'],r['was'],r['became']) in allowed, r
        del r['seconds']
        results.append(r)
if len(parts)==7:
    with open(work/'mutation-results.tsv','w') as f:
        output=csv.DictWriter(f,fieldnames=results[0].keys(),delimiter='\t',lineterminator='\n')
        output.writeheader()
        output.writerows(results)
    print('kmutate',len(results),'seeded,',sum(r['result']=='refused' for r in results),'refused')
