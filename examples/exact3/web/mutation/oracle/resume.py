"""Hash the exact replay material and retain verifiable per-file samples."""
import hashlib,json,os,shutil
from pathlib import Path

def digest(payload):
    return hashlib.sha256(payload).hexdigest()

def fingerprint(source,limit):
    order=Path('order').read_text()+Path('oracle/saves/order').read_text()
    files=[Path(p) for p in order.splitlines()]
    scripts=['oracle/mutants.py','oracle/resume.py','oracle/test_report.py','order','oracle/saves/order']
    shared=['../types.lsrk','../shared/plan_view.lsrk']
    shared+=[p for p in files if 'fn ' not in p.read_text()]
    shared+=sorted(Path('vendor').rglob('*.lsrk'))
    return dict(k=os.environ['K_PIN'],rust=os.environ['EXACT3_PIN'],limit=limit,seed=1,
        runner=digest(Path(shutil.which('kmutate')).read_bytes()),
        helpers=digest(source[source.index('\nfn web_sanitize_append'):].encode()),
        files={str(p):digest(Path(p).read_bytes()) for p in scripts+shared})

def atomic(path,data):
    temp=path.with_suffix('.tmp')
    temp.write_text(json.dumps(data,indent=2,sort_keys=True)+'\n')
    temp.replace(path)

def load(path,stamp):
    if not path.exists():return {}
    data=json.loads(path.read_text())
    if data['inputs']!=stamp:return {}
    return data['samples']

def matches(entry,inputs):
    if not entry or entry['inputs']!=inputs:return False
    return entry['hash']==digest(json.dumps([entry['tsv'],entry['checks']],sort_keys=True).encode())
