"""Validate the exact sweep inputs and account for every surviving change."""
import csv
import hashlib
import json
import os
from pathlib import Path
import tempfile
from refresh import stage

here=Path(__file__).resolve().parent

def audit(work,compiler):
    os.environ['STORAGE_PIN']=compiler
    counts={}
    table=[]
    survivors=[]
    for name in Path('sources.order').read_text().split():
        with tempfile.TemporaryDirectory(dir=work) as d:
            digest=stage(work,name,Path(d))
        rows=[r for r in csv.DictReader((here/'sweep.tsv').open(),delimiter='\t') if r['file']==name]
        assert rows and len(rows)<=40,name
        for row in rows:
            assert row['file']==name
            assert row['result'] in ('refused','SURVIVED')
            if row['result']=='SURVIVED':
                survivors.append([name,row['line'],row['was'],row['became']])
        table.extend(rows)
        counts[name]=dict(inputs=digest,compiler=compiler,tried=len(rows),refused=sum(r['result']=='refused' for r in rows))
    report=dict(files=counts,sha256=hashlib.sha256((here/'sweep.tsv').read_bytes()).hexdigest())
    assert json.loads((here/'sweep.json').read_text())==report,'stale sweep. Run ./check.sh sweep'
    reasons=list(csv.reader(Path('mutation-survivors.tsv').open(),delimiter='\t'))[1:]
    assert [r[:4] for r in reasons]==survivors and all(len(r)==5 and r[4] for r in reasons)
    return dict(tried=len(table),refused=len(table)-len(survivors),equivalent=len(survivors),
                files=len(counts),sha256=report['sha256'])
