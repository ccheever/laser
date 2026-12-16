"""Bind the recorded sample to its replay inputs. Never run a sweep in check.sh."""
import csv, hashlib, json, os
from collections import Counter
from pathlib import Path
import library

root=library.root
oracle=root/'oracle'
manifest=oracle/'sample.json'
retained={p.name for p in root.glob('*.lsrk') if p.name!='count_walk.lsrk'}

def snapshot(pin):
    paths=set(root.glob('*.lsrk'))|set(root.glob('vendor/**/*.lsrk'))
    paths.update(oracle.glob('*.lsrk'))
    paths.update(oracle.glob('*.tsv'))
    paths.update(root/p for p in ['sources.txt','mutation-survivors.tsv','repro/count-scope.lsrk',
                                  'check.sh','vendor/base/SNAPSHOT'])
    paths.update(root.parent/p for p in ['types.lsrk',*library.modules])
    paths.update(oracle/p for p in ['sample.sh','mutant.py','pilot.rs','build_pilot.py','library.py',
                                    'check.py','count_services.py','test_report.py','mutations.py'])
    digests={os.path.relpath(p,root):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(paths)}
    def read(path):
        with path.open() as f:return list(csv.DictReader(f,delimiter='\t'))
    samples=read(oracle/'km-sample.tsv')
    assert all(r['result'] in ('refused','SURVIVED') for r in samples)
    assert all(r['compiler']==pin for r in samples)
    key=lambda r:tuple(r[k] for k in ('file','line','was','became'))
    survivors=read(root/'mutation-survivors.tsv')
    assert all(r['reason'].strip() for r in survivors)
    assert Counter(map(key,survivors))==Counter(key(r) for r in samples if r['result']=='SURVIVED')
    counts=Counter(r['file'] for r in samples)
    assert set(counts)=={p.name for p in root.glob('*.lsrk')} and max(counts.values())<=40
    return dict(compiler=pin,seed=813,retained=sorted(retained),files=dict(counts),
                refused=len(samples)-len(survivors),equivalent=len(survivors),sha256=digests)

def verify(pin):
    current=snapshot(pin)
    before=json.loads(manifest.read_text())
    if current!=before:
        changed=[k for k,v in current['sha256'].items() if before['sha256'].get(k)!=v]
        raise AssertionError(('mutation sample changed',changed))
    return dict(manifest_sha256=hashlib.sha256(manifest.read_bytes()).hexdigest(),
                **{k:v for k,v in current.items() if k!='sha256'})

if __name__=='__main__':
    import sys
    assert sys.argv[1:]==['--record']
    manifest.write_text(json.dumps(snapshot(os.environ['K_PIN']),indent=2,sort_keys=True)+'\n')
