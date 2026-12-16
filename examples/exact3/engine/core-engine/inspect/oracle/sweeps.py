"""Verify the recorded mutation sweeps against what they were computed on.

Each row of oracle/mutation-pins.tsv names the compiler, the mutated file's
sha256 and `inputs`: a digest of the exact K program and tests each sweep
stage ran (oracle/mutate.py --emit, which joins types.lsrk, the vendored
and sibling K, the replayed vectors and test files), the wasm test runner
and the stage commands. A row holds only while all of these are unchanged;
otherwise the file is swept again (oracle/mutate.sh FILE-STEM).

    python3 oracle/sweeps.py                 verify every row
    python3 oracle/sweeps.py --record STEM   record a finished sweep of STEM
"""
from collections import Counter
import csv, hashlib, os, re, subprocess, sys, tempfile
from pathlib import Path as P

FIELDS=['file','compiler','sha256','inputs','refused','total']
COMMANDS=b'laser build SRC --lean --target=wasm32 --dev -o test.wasm; node wasm_test.js test.wasm'

def read(name):
    with open(name) as f:
        return list(csv.DictReader(f,delimiter='\t'))

def compiler():
    return re.search(r'git=([0-9a-f]{40})',subprocess.check_output([os.environ['LASER'],'--version'],text=True))[1]

def inputs(stem,pin):
    env=dict(os.environ,CE_TYPES=str(P('../types.lsrk').resolve()),CE_WASM=str(P('../oracle/wasm_test.js').resolve()))
    h=hashlib.sha256(pin.encode()+b'\0'+COMMANDS)
    h.update(hashlib.sha256(P('../oracle/wasm_test.js').read_bytes()).digest())
    stages=[[]]+([['--live']] if stem=='canonical' else [])
    with tempfile.TemporaryDirectory() as tmp:
        for extra in stages:
            out=P(tmp,'src.lsrk')
            subprocess.run([sys.executable,'-B','oracle/mutate.py',stem,*extra,'--emit',out],env=env,check=True)
            h.update(' '.join(extra).encode()+b'\0'+hashlib.sha256(out.read_bytes()).digest())
    return h.hexdigest()

def key(row):
    return tuple(row[k] for k in ('file','line','was','became'))

def write(rows):
    with open('oracle/mutation-pins.tsv','w',newline='') as f:
        w=csv.DictWriter(f,FIELDS,delimiter='\t',lineterminator='\n')
        w.writeheader()
        w.writerows(rows)

def counts(file):
    raw=read(P('oracle/mutations',file.stem+'.tsv'))
    for r in raw:
        assert r['file']==file.name and r['result'] in ('refused','SURVIVED'),r
    return raw

def record(stem):
    pin=compiler()
    rows=[r for r in read('oracle/mutation-pins.tsv') if r['file']!=stem+'.lsrk']
    file=P(stem+'.lsrk')
    raw=counts(file)
    rows.append(dict(file=file.name,compiler=pin,sha256=hashlib.sha256(file.read_bytes()).hexdigest(),
        inputs=inputs(stem,pin),refused=sum(r['result']=='refused' for r in raw),total=len(raw)))
    write(sorted(rows,key=lambda r:r['file']))

def check():
    pin=compiler()
    pins=read('oracle/mutation-pins.tsv')
    assert Counter(row['file'] for row in pins)==Counter(p.name for p in P().glob('*.lsrk'))
    survivors=Counter()
    refused=total=0
    stale=[]
    for row in pins:
        file=P(row['file'])
        if row['compiler']!=pin or hashlib.sha256(file.read_bytes()).hexdigest()!=row['sha256'] \
                or inputs(file.stem,pin)!=row['inputs']:
            stale.append(file.name)
            continue
        raw=counts(file)
        killed=sum(r['result']=='refused' for r in raw)
        assert killed==int(row['refused']) and len(raw)==int(row['total']),file
        survivors.update(key(r) for r in raw if r['result']=='SURVIVED')
        refused+=killed
        total+=len(raw)
    assert not stale,('sweep again: '+' '.join(stale))
    notes=read('mutation-survivors.tsv')
    assert all(r['reason'] for r in notes) and survivors==Counter(map(key,notes)),(survivors-Counter(map(key,notes)),Counter(map(key,notes))-survivors)
    print(len(pins),'source pins,',refused,'of',total,'refused,',len(notes),'survivors accounted for')
    return dict(pins=len(pins),refused=refused,total=total,survivors=len(notes))

if __name__=='__main__':
    if sys.argv[1:2]==['--record']:
        for stem in sys.argv[2:]: record(stem)
    else:
        check()
