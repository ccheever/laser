"""Verify the sampled program, joined sources, fixed answers and mutation commands."""
import os,csv,hashlib,json
from pathlib import Path as P

def digest(p):
    return hashlib.sha256(P(p).read_bytes()).hexdigest()

def verify():
    records=json.loads(P('oracle/sweeps.json').read_text())
    counts={}
    for name,spec in records.items():
        for path,sha in spec['sha256'].items():
            if digest(path)!=sha:raise RuntimeError('stale sweep input '+path)
        if spec['compiler']!=os.environ['K_PIN']:
            print('Historical sweep, compiler '+spec['compiler']+' for '+name,flush=True)
        with open(spec['table']) as f:
            rows=[r for r in csv.DictReader(f,delimiter='\t') if r['file']==name]
        assert rows and all(r['result'] in ('refused','SURVIVED') for r in rows)
        counts[name]=dict(compiler=spec['compiler'],seeded=len(rows),refused=sum(r['result']=='refused' for r in rows))
    return counts
