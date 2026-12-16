"""Distinguish the checked checkout from historical, per-file sweep inputs."""
from pathlib import Path
import hashlib,json,os

def digest(b):
    return hashlib.sha256(b).hexdigest()

def tree(root,files):
    pairs=[(str(f.relative_to(root)),digest(f.read_bytes())) for f in sorted(files) if f.is_file()]
    assert pairs
    return digest(json.dumps(pairs,separators=(',',':')).encode())

def inputs(root,pin,binary):
    modules=root/'modules'
    o=root/'oracle'
    scripts='seed.py cases.py mutants.py wasm.mjs sweep.py source.py results.py base.py clang'.split()
    return dict(laser=pin,compiler_sha256=binary,
        modules_sha256=tree(root,[modules]+[root/f for f in modules.read_text().split()]),
        tests_sha256=tree(root,[*o.glob('*.lsrk'),*(o/'seeds').glob('*.lsrk')]),
        vectors_sha256=digest((o/'vectors.txt').read_bytes()),
        scripts_sha256=tree(root,[o/f for f in scripts]),
        vendor_sha256=tree(root,(root/'vendor').rglob('*')))

def current():
    return inputs(Path('.'),os.environ.get('K_PIN') or os.environ['LASER_PIN'],
                  digest(Path(os.environ['LASER']).read_bytes()))

def verify():
    data=json.loads(Path('mutation-evidence.json').read_text())
    assert data['checkout']==current(),'mutation input changed, review the affected file receipts'
    assert data['survivors_sha256']==digest(Path('mutation-survivors.tsv').read_bytes())
    assert set(data['files'])=={f for f in Path('modules').read_text().split() if not f.startswith('vendor/')}
    for name,row in data['files'].items():
        assert row['sha256']==digest(Path(name).read_bytes()),name
        assert row['seeded']==row['refused']+row['survived'] and row['seeded']<=40
        receipt=data['batches'][row['batch']]
        assert receipt['laser']==row['laser'] and receipt['compiler_sha256']==row['compiler_sha256']
        assert len(row['selected_sha256'])==64
        if name not in data.get('reused',[]): assert receipt==data['checkout']
    for key in ('seeded','refused','survivors'):
        assert data[key]==sum(row['survived' if key=='survivors' else key] for row in data['files'].values())
    assert data['timed_out']==0
    print('Verified sweep input hashes,',len(data.get('reused',[])),'historical file receipts',flush=True)
    return {k:data[k] for k in ('seeded','refused','survivors','timed_out','checkout')}

if __name__=='__main__': verify()
