"""Fingerprint all sweep inputs, including the actual generated K replay."""
import hashlib,json,os,sys
from pathlib import Path

def digest(data):
    return hashlib.sha256(data).hexdigest()

def fingerprint(name,compiler,program,tests):
    source=Path(name+'.lsrk')
    ledger=Path('oracle/'+name+'-mutations.tsv')
    assert len(ledger.read_text().splitlines())>1
    inputs={str(p):digest(p.read_bytes()) for p in Path('vendor').rglob('*') if p.is_file()}
    inputs['compiler']=compiler
    inputs['program']=digest(program.encode())
    inputs['tests']=digest(tests.encode())
    return dict(source=digest(source.read_bytes()),compiler=compiler,ledger=digest(ledger.read_bytes()),
                inputs=digest(json.dumps(inputs,sort_keys=True).encode()))

if __name__=='__main__':
    import check
    path=Path('oracle/sweep-pins.json')
    pins=json.loads(path.read_text()) if path.is_file() else {}
    for name in sys.argv[1:]:
        pins[name]=fingerprint(name,os.environ['K_PIN'],check.program(name),check.replays(name)[name])
    path.write_text(json.dumps(pins,indent=2,sort_keys=True)+'\n')
