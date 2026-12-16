"""Audit the source pins, survivor inventory and the three shared-record sweeps."""
from collections import Counter
import csv, hashlib, os, re, subprocess, sys
from pathlib import Path as P

def read(name):
    with open(name) as f:
        return list(csv.DictReader(f,delimiter='\t'))

def fingerprint(compiler):
    paths=[P(p) for p in ['../types.lsrk','../oracle/wasm_test.js','oracle/mutate.py',
        'oracle/replay.py','oracle/providers.py','join.list']]
    for name in ['views','projection_store','shell','journal_store']:
        paths.append(P('../shared',name+'.lsrk'))
    for name in ['strings','wire']:
        paths.append(P('../vendor/engine/core-eval',name+'.lsrk'))
    paths.extend(P(p) for p in P('join.list').read_text().splitlines())
    paths.extend(P('vendor').rglob('*.lsrk'))
    paths.extend(P('oracle').glob('*.lsrk'))
    paths.extend(P('oracle').glob('*.tsv'))
    paths.append(P('mutation-survivors.tsv'))
    paths.extend(P('oracle/mutations',group+'.tsv') for group in ('loans','styles','subjects'))
    h=hashlib.sha256(compiler.encode())
    for path in sorted(set(paths)):
        h.update(str(path).encode()+b'\0'+hashlib.sha256(path.read_bytes()).digest())
    return h.hexdigest()

def key(row):
    return tuple(row[k] for k in ('file','line','was','became'))

def check():
    compiler=re.search(r'git=([0-9a-f]{40})',subprocess.check_output([os.environ['LASER'],'--version'],text=True))[1]
    pins=read('oracle/mutation-pins.tsv')
    assert Counter(row['file'] for row in pins)==Counter(p.name for p in P().glob('*.lsrk'))
    survivors=Counter()
    refused=total=0
    for row in pins:
        file=P(row['file'])
        assert row['compiler']==compiler and hashlib.sha256(file.read_bytes()).hexdigest()==row['sha256'],file
        raw=read(P('oracle/mutations',file.stem+'.tsv'))
        killed=sum(r['result']=='refused' for r in raw)
        assert killed==int(row['refused']) and len(raw)==int(row['total']),file
        for r in raw:
            assert r['file']==file.name and r['result'] in ('refused','SURVIVED')
            if r['result']=='SURVIVED':
                survivors[key(r)]+=1
        refused+=killed
        total+=len(raw)
    notes=read('mutation-survivors.tsv')
    assert all(r['reason'] for r in notes) and survivors==Counter(map(key,notes))
    digest=fingerprint(compiler)
    path=P('oracle/mutations/shared-inputs.sha256')
    if sys.argv[1:]==['--record-shared']:
        path.write_text(digest+'\n')
    assert path.read_text().strip()==digest
    print(len(pins),'source pins,',refused,'of',total,'refused,',len(notes),'survivors accounted for')

if __name__=='__main__':
    check()
