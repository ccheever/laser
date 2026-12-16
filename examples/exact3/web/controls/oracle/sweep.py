"""Retain only samples run on the same compiler, tests, vectors and vendor bytes."""
import hashlib, json, os
from pathlib import Path

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def inputs():
    files=[Path('../types.lsrk'),Path('oracle/private.lsrk'),
           Path('oracle/wasm.mjs'),*(p for p in Path('vendor').rglob('*') if p.is_file())]
    for suffix in ['*.tsv','*.jsonl']:
        files.extend(Path('oracle').glob(suffix))
    hashes={str(p):digest(p) for p in sorted(files)}
    # Only the preamble and trial run inside each mutated copy.
    trial=Path('oracle/mutate.py').read_bytes().split(b'def audit(')[0]
    hashes['oracle/mutate.py:trial']=hashlib.sha256(trial).hexdigest()
    return hashes

def recorded():
    path=Path('oracle/sweep.json')
    if os.environ.get('CONTROL_RESWEEP')=='1' or not path.is_file():return {},None
    old=json.loads(path.read_text())
    if old['compiler_pin']!=os.environ['K_PIN'] or old['inputs']!=inputs():return {},None
    files={p.name for p in Path('.').glob('*.lsrk') if digest(p)==old['sources'].get(p.name)}
    data=old['result']
    assert data['seed']==1172 and data['limit_per_file']==40
    assert data['refused']+len(data['survivors'])==data['sampled']==sum(data['counts'].values())
    assert set(data['counts'])==set(old['sources'])
    return {k:v for k,v in data['counts'].items() if k in files},old


def identity():
    return dict(compiler_pin=os.environ['K_PIN'],inputs=inputs(),
                sources={p.name:digest(p) for p in sorted(Path('.').glob('*.lsrk'))})

def save(work,revision):
    import results
    info=json.loads((work/'sweep-inputs.json').read_text())
    assert info==identity()
    info.update(revision=revision,command='python3 -B oracle/mutate.py 40',
                result=results.mutations(work,40))
    Path('oracle/sweep.json').write_text(json.dumps(info,indent=2)+'\n')
