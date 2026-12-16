"""Bind a sweep to its inputs. Historical campaigns stay on their original pin."""
import csv, hashlib
from pathlib import Path

def digest(data):
    return hashlib.sha256(data).hexdigest()

def inputs(root, pin):
    # Include every suite, even for files shared across several modules.
    files=['join.py','oracle/mutate.py','oracle/pilot.rs','oracle/wasm.js']
    for pattern in ['*.lsrk','vendor/**/*.lsrk','oracle/*.lsrk','oracle/*.bin','oracle/*.panic']:
        files.extend(str(p.relative_to(root)) for p in root.glob(pattern))
    items=[f'{name}\t{digest((root/name).read_bytes())}' for name in sorted(files)]
    return digest(('\n'.join([pin,*items])+'\n').encode())

def verify(root, pin):
    oracle=root/'oracle'
    def read(path):
        return list(csv.DictReader(path.read_text().splitlines(),delimiter='\t',quoting=csv.QUOTE_NONE))
    counts=read(oracle/'kmutate-counts.tsv')
    assert sorted(c['file'] for c in counts)==sorted(p.name for p in root.glob('*.lsrk'))
    key=lambda r: tuple(r[k] for k in ('file','line','was','became'))
    reasons={key(r) for r in read(root/'mutation-survivors.tsv') if r['reason'].strip()}
    trials=read(oracle/'kmutate.tsv')
    current=inputs(root,pin)
    replay=[]
    for c in counts:
        name=c['file']
        assert digest((root/name).read_bytes())==c['source_sha256'], name
        results=[r for r in trials if r['file']==name]
        assert len(results)==int(c['seeded'])<=40 and int(c['timeout'])==0
        assert sum(r['result']=='refused' for r in results)==int(c['refused'])
        assert sum(r['result']=='SURVIVED' for r in results)==int(c['survived'])
        assert all(r['result']=='refused' or key(r) in reasons for r in results)
        if c['revision']=='current':
            assert c['compiler_pin']==pin and c['inputs_sha256']==current, name
            replay.append(name)
    assert sum(int(c['seeded']) for c in counts)==len(trials)
    return dict(inputs_sha256=current,verified=replay,historical=len(counts)-len(replay))
