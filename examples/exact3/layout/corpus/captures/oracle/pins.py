"""Verify the sampled mutations before running the expensive differential."""
from pathlib import Path
import csv
import hashlib
import json
import os
from mutants import prune, relevant

root=Path('captures')
folder=root/'oracle'
manifest=folder/'mutation-pins.json'
sample=folder/'mutation-sample.tsv'

def sha(data):
    return hashlib.sha256(data).hexdigest()

def fingerprints(code,tests):
    result={}
    with sample.open() as f:
        samples=list(csv.DictReader(f,delimiter='\t'))
    def key(row):
        return tuple(row[k] for k in ('file','line','was','became'))
    with (root/'mutation-survivors.tsv').open() as f:
        reasons={key(r) for r in csv.DictReader(f,delimiter='\t') if r['reason'].strip()}
    assert reasons=={key(r) for r in samples if r['result']=='SURVIVED'},'check mutation-survivors.tsv'
    for src in sorted(root.glob('*.lsrk')):
        group=[r for r in samples if r['file']==str(src)]
        assert len(group)==4 and all(r['result'] in ('refused','SURVIVED') for r in group),src
        unit,n=prune(code,tests,lambda name,body:relevant(src.stem,name,body))
        result[src.name]=dict(source=sha(src.read_bytes()),unit=sha(unit.encode()),tests=n,
                              refused=sum(r['result']=='refused' for r in group),tried=len(group))
    assert len(samples)==sum(r['tried'] for r in result.values())
    scripts=[root/'check.sh']+[folder/p for p in ['fixed.py','mutants.py','sweep.sh','source.py']]
    scripts.extend(Path('oracle')/p for p in ['check.py','group.py','vectors.py','harness.py'])
    return dict(compiler=os.environ['K_PIN'],seed=1186,
                vendors={str(p):sha(p.read_bytes()) for p in sorted(root.glob('vendor/**/*.lsrk'))},
                scripts={str(p):sha(p.read_bytes()) for p in scripts},
                joined=sha(code.encode()),replay=sha(tests.encode()),
                vectors=sha((folder/'cases.jsonl.xz').read_bytes()),
                sample=sha(sample.read_bytes()),files=result)

def verify_samples(code,tests):
    expected=json.loads(manifest.read_text())['current']
    actual=fingerprints(code,tests)
    changed=[]
    for field in sorted(set(expected)|set(actual)):
        if expected.get(field)==actual.get(field):
            continue
        if isinstance(actual.get(field),dict):
            old=expected.get(field,{})
            changed.extend(k for k in sorted(set(old)|set(actual[field])) if old.get(k)!=actual[field].get(k))
        else:
            changed.append(field)
    assert not changed,'mutation inputs changed, inspect affected units: '+', '.join(changed)
    return actual['files']
