"""Bind retained mutation observations to the replay inputs, never to a lane."""
import csv, hashlib, json
from pathlib import Path

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def sweep_inputs(pin):
    files=[Path('order'),Path('fields.lsrk'),Path('oracle/sweep.py'),
           Path('oracle/sweeps.tsv'),Path('mutation-survivors.tsv')]
    files+=list(Path('oracle').glob('*.lsrk'))
    files+=[Path(name) for name in Path('order').read_text().split()]
    files+=[f for f in Path('vendor').rglob('*') if f.is_file()]
    return dict(compiler=pin,inputs={str(f):sha(f) for f in sorted(set(files))})

def check_sweeps(pin):
    manifest=Path('oracle/sweep-inputs.json')
    expected=json.loads(manifest.read_text())
    actual=sweep_inputs(pin)
    changed=[key for key in actual['inputs'].keys()|expected['inputs'].keys()
             if actual['inputs'].get(key)!=expected['inputs'].get(key)]
    if actual!=expected:
        raise RuntimeError(f'Sweep inputs changed: {sorted(changed)}, compiler {pin} vs {expected["compiler"]}')
    with open('oracle/sweeps.tsv') as stream:
        samples=list(csv.DictReader(stream,delimiter='\t'))
    with open('mutation-survivors.tsv') as stream:
        reasons={(r['file'],r['line']) for r in csv.DictReader(stream,delimiter='\t') if r['reason']}
    assert all(r['result']=='refused' or (r['result']=='SURVIVED' and (r['file'],r['line']) in reasons) for r in samples)
    for r in samples:
        assert Path(r['file']).read_text().splitlines()[int(r['line'])-1].strip()==r['source'].strip(),r
    return dict(manifest=sha(manifest),sampled=len(samples),refused=sum(r['result']=='refused' for r in samples))

def check_base(root):
    files=sorted((root/'vendor/base').rglob('*.lsrk'))
    if not files: return {}
    exact=next(p for p in root.parents if p.name=='exact3')
    newest=max((p for p in (exact/'base/snapshot').iterdir() if p.name.isdigit()),key=lambda p:int(p.name))
    snapshots={}
    for file in files:
        name=file.relative_to(root/'vendor/base')
        if file.read_bytes()!=(newest/name).read_bytes():
            raise RuntimeError(f'Update vendor/base/{name} from snapshot {newest.name}')
        print(f'vendor/base/{name} matches snapshot {newest.name}')
        snapshots[str(name)]=newest.name
    return snapshots
