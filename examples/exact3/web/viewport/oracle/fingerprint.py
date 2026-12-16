"""A mutation transcript is reusable only with all inputs it exercised."""
import hashlib,os
from pathlib import Path

def digest(directory,private):
    h=hashlib.sha256()
    def add(key,data):
        h.update(key.encode()+b'\0'+len(data).to_bytes(8,'big')+data)
    add('compiler',os.environ['K_PIN'].encode())
    add('private',private.encode())
    for name in Path('order').read_text().splitlines():
        add(name,Path(name).read_bytes())
    paths=[p for root in ('vendor','oracle/vendor') for p in Path(root).rglob('*') if p.is_file()]
    paths.extend(Path('oracle').glob('*.jsonl'))
    paths.extend(map(Path,['oracle/fields.tsv','oracle/wasm.mjs','oracle/audit.py',
                          'oracle/pressure.py','oracle/stage.py','order','round2.order']))
    for p in sorted(paths): add(str(p),p.read_bytes())
    for p in sorted(directory.glob('*.lsrk')):
        if p.name in ('walk.lsrk','versions.lsrk','plan_view.lsrk','policy.lsrk','types.lsrk'):
            add('stage/'+p.name,p.read_bytes())
    return h.hexdigest()

def trial_digest(directory):
    """Inputs of the Wasm fault trials, independent of Rust-only archives."""
    import audit,inspect,mutate
    from recheck import tests
    paths=[Path(p) for p in Path('order').read_text().splitlines()]
    paths+=list(Path('oracle').glob('*.jsonl'))
    paths+=list(Path('oracle').glob('*.lsrk'))
    paths+=list(Path('vendor/base').glob('*.lsrk'))+list(Path('vendor/contract').glob('*.lsrk'))
    paths+=list(map(Path,['order','round2.order','oracle/fields.tsv','oracle/wasm.mjs',
        'oracle/pressure.py','oracle/stage.py','oracle/refusals.py','oracle/pointer_guards.py',
        'oracle/vendor/web/sanitize/sanitize.lsrk','../types.lsrk']))
    data={str(p):p.read_bytes() for p in paths}
    for name in ['walk','versions','plan_view','policy','types','number']:
        data['stage/'+name]=(directory/(name+'.lsrk')).read_bytes()
    data.update(compiler=os.environ['K_PIN'].encode(),private=tests().encode(),
                audit_trial=inspect.getsource(audit.trial).encode(),
                sample_trial=inspect.getsource(mutate.trial).encode())
    return {key:hashlib.sha256(value).hexdigest() for key,value in sorted(data.items())}

def verified(directory):
    """Refuse to reuse a sweep if any tested byte, program or outcome moved."""
    import json
    folder=Path('oracle/audit/round2')
    record=json.loads((folder/'record.json').read_text())
    assert record['original_inputs']==(folder/'inputs.sha256').read_text().strip()
    assert record['compiler']==os.environ['K_PIN']
    current=trial_digest(directory)
    changed=[k for k in sorted(set(current)|set(record['files'])) if current.get(k)!=record['files'].get(k)]
    assert not changed,('changed mutation inputs',changed)
    for path,want in record['transcripts'].items():
        assert hashlib.sha256(Path(path).read_bytes()).hexdigest()==want,path
    return record
