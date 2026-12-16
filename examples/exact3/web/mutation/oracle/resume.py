"""Reuse a completed phase only when its implementation and inputs match."""
import hashlib,json,os
from pathlib import Path

def digest(payload):
    return hashlib.sha256(payload).hexdigest()

def fingerprint(source,cases,files):
    files=[*files,*sorted(Path('vendor').rglob('*.lsrk'))]
    return dict(k=os.environ['K_PIN'],rust=os.environ['EXACT3_PIN'],
        source=digest(source.encode()),cases=digest(cases.encode()),
        files={str(p):digest(Path(p).read_bytes()) for p in files})

def seal(root,data):
    logs={p.name:digest(p.read_bytes()) for p in sorted(root.glob('*.tsv'))}
    assert logs
    (root/'stamp.json').write_text(json.dumps(dict(inputs=data,logs=logs),sort_keys=True))

def verify(root,data):
    if not (root/'stamp.json').exists():return False
    stamp=json.loads((root/'stamp.json').read_text())
    if not data['k'] or stamp['inputs']!=data:return False
    return all((root/name).is_file() and digest((root/name).read_bytes())==value for name,value in stamp['logs'].items())
