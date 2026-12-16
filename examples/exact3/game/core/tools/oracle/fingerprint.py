"""Seal only immediately after a fresh sweep."""
import csv
import hashlib
import json
import os
from pathlib import Path
import subprocess as sp
import sys
import fixed
from filter import select

home=fixed.home

def fingerprint(subject):
    digest=hashlib.sha256()
    digest.update(sp.check_output([fixed.laser,'--version']))
    for path in [home/'join',home/(subject+'.lsrk'),*sorted((home/'vendor').rglob('*.lsrk')),
                 *(home/'oracle'/f for f in ('fixed.py','vectors.py','filter.py','wasm.mjs','sweep.sh','fingerprint.py','stock.tsv','cases.lsrk'))]:
        digest.update(path.read_bytes())
    digest.update(fixed.library().encode())
    digest.update(select(fixed.tests(),subject).encode())
    return digest.hexdigest()

def result(subject):
    path=home/('mutation-'+subject+'.tsv')
    rows=list(csv.DictReader(path.open(),delimiter='\t'))
    assert rows and all(r['file']==subject+'.lsrk' and r['result'] in ('refused','SURVIVED') for r in rows)
    return dict(inputs=fingerprint(subject),results=hashlib.sha256(path.read_bytes()).hexdigest(),
                tried=len(rows),refused=sum(r['result']=='refused' for r in rows))

def verify():
    receipt=json.loads((home/'mutation.json').read_text())
    actual={Path(name).stem:result(Path(name).stem) for name in (home/'join').read_text().splitlines()}
    for name in actual:
        assert actual[name]==receipt.get(name),name+' needs a new sweep'
    return actual

if __name__=='__main__':
    if sys.argv[1]=='seal':
        path=home/'mutation.json'
        obj=json.loads(path.read_text()) if path.exists() else {}
        obj[sys.argv[2]]=result(sys.argv[2])
        path.write_text(json.dumps(obj,indent=2,sort_keys=True)+'\n')
    else:
        verify()
