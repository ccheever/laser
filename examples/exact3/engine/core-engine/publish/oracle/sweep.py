"""Describe the exact K program tested by a kmutate sample."""
import hashlib, json, subprocess
from pathlib import Path as P
import run, pairs, mutations, deltas, geometry

def digest(data):
    return hashlib.sha256(data).hexdigest()

def inputs():
    source=run.source_code()
    files=sorted([*P('.').glob('*.lsrk'),*P('vendor').rglob('*.lsrk'),
                  *P('oracle').glob('*.txt'),*P('oracle').glob('*.lsrk'),P('oracle/standalone.list'),
                  P('check.sh'),P('oracle/matcher.jsonl'),
                  *(P('oracle')/(f+'.py') for f in
                    ['run','sweep','controller','pairs','geometry','mutations','deltas'])])
    # Hash the generated program too. This covers imported siblings and
    # generators without tying the stamp to unrelated changes to Cargo.
    program=(source+P('oracle/inspect.lsrk').read_text()+mutations.allocation_probes(source)
             +run.replays(P('oracle/receipts.txt').read_text())+pairs.tests(P('oracle/pairs.txt').read_text())
             +deltas.tests()+geometry.tests()+pairs.matcher()+P('oracle/limits.lsrk').read_text())
    data=dict(compiler=subprocess.check_output([run.laser,'--version'],text=True).strip(),
              sha256=digest(source.encode()),program=digest(program.encode()),
              files={str(path):digest(path.read_bytes()) for path in files})
    data['key']=digest(json.dumps(data,sort_keys=True).encode())
    return data

if __name__=='__main__':
    import sys
    current=inputs()
    if 'verify' in sys.argv:
        saved=json.loads(P('oracle/mutation/slots-inputs.json').read_text())
        assert current==saved, 'controller sweep inputs changed'
        print('controller sweep inputs verified',current['key'],flush=True)
    else:
        print(json.dumps(current,indent=2))
