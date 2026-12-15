"""Use update 6's per-file sweep exception only for identical inputs."""
import hashlib, json, os
from pathlib import Path

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def inputs():
    files=[Path('../types.lsrk'),Path('mutation-survivors.tsv'),Path('oracle/private.lsrk'),
           Path('oracle/wasm.mjs'),*Path('vendor/base').rglob('*.lsrk')]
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
    if old['inputs']!=inputs():return {},None
    files={p.name for p in Path('.').glob('*.lsrk') if digest(p)==old['sources'].get(p.name)}
    data=old['result']
    assert data['seed']==1172 and data['limit_per_file']==40
    assert data['refused']+len(data['survivors'])==data['sampled']==sum(data['counts'].values())
    assert set(data['counts'])==set(old['sources'])
    return {k:v for k,v in data['counts'].items() if k in files},old
