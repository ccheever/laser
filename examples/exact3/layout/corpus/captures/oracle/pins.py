"""Fingerprint the reachable test unit and retain historical samples separately."""
from pathlib import Path
import csv
import hashlib
import json
import os
from mutants import prune, relevant

root=Path('captures')
folder=root/'oracle'
manifest=folder/'mutation-pins.json'

def sha(data):
    return hashlib.sha256(data).hexdigest()

def fingerprints(code,tests):
    result={}
    with (folder/'mutation-sample.tsv').open() as f:
        samples=list(csv.DictReader(f,delimiter='\t'))
    for src in sorted(root.glob('*.lsrk')):
        group=[r for r in samples if r['file']==str(src)]
        assert len(group)==4 and all(r['result'] in ('refused','SURVIVED') for r in group)
        unit,n=prune(code,tests,lambda name,body:relevant(src.stem,name,body))
        result[src.name]=dict(source=sha(src.read_bytes()),unit=sha(unit.encode()),tests=n,
                              refused=sum(r['result']=='refused' for r in group),tried=len(group))
    scripts=[folder/p for p in ['run.py','mutants.py','sweep.sh','source.py']]
    scripts.extend(Path('oracle')/p for p in ['check.py','group.py'])
    return dict(compiler=os.environ['K_PIN'],seed=1186,
                vendors={str(p):sha(p.read_bytes()) for p in sorted(root.glob('vendor/**/*.lsrk'))},
                scripts={str(p):sha(p.read_bytes()) for p in scripts},
                vectors=sha((folder/'cases.jsonl.xz').read_bytes()),
                sample=sha((folder/'mutation-sample.tsv').read_bytes()),files=result)

def verify_samples(code,tests):
    recorded=json.loads(manifest.read_text())
    actual=fingerprints(code,tests)
    assert recorded['current']==actual,'mutation inputs changed, inspect affected units'
    return {f:actual['files'][f] for f in recorded['rerun']}
