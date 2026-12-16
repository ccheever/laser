"""Bind each new sweep to its exact test, script, implementation and tool inputs."""
import csv
import hashlib
import json
import os
from pathlib import Path
import sys
from inputs import imports

root=Path('ledger')
folder=root/'oracle'
data=folder/'sweeps'
# These dependencies are the same inputs the isolated replay uses. A new
# owner in join.txt does not change the result for an unrelated module.
def modules(stem):
    return {'ledger_batch':['shape','strata'], 'witness_context':['strata'],
            'representative_rows':['ledger']}[stem]+[stem]

def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def snapshot(stem):
    tsv=data/(stem+'.tsv')
    paths=[folder/p for p in ['sweep.py','sweep.sh','inputs.py','provenance.py',stem+'_checks.lsrk']]
    paths.extend(root/(m+'.lsrk') for m in modules(stem))
    paths.extend([Path('oracle/group.py'),Path('oracle/check.py'),Path('styles/join.txt'),tsv])
    paths.extend(p for p in Path('.').rglob('*.lsrk') if 'vendor' in p.parts)
    rows=list(csv.DictReader(tsv.read_text().splitlines(),delimiter='\t',quoting=csv.QUOTE_NONE))
    assert len(rows)==40
    source=(root/(stem+'.lsrk')).read_text().splitlines()
    for r in rows:
        assert r['file']==stem+'.lsrk' and r['result'] in ('refused','SURVIVED')
        assert source[int(r['line'])-1].strip()==r['source'].strip(),r
    return dict(compiler=os.environ['K_PIN'],binary=digest(os.environ['LASER']),
                shared_and_producers=hashlib.sha256(imports.encode()).hexdigest(),
                inputs={str(p):digest(p) for p in sorted(paths)},
                sampled=len(rows),refused=sum(r['result']=='refused' for r in rows))

def verify():
    records={}
    for path in sorted(folder.glob('*_checks.lsrk')):
        stem=path.name.removesuffix('_checks.lsrk')
        actual=snapshot(stem)
        assert actual==json.loads((data/(stem+'.json')).read_text()),'stale mutation sample: '+stem
        records[stem]={k:actual[k] for k in ('compiler','sampled','refused')}
    return records

if __name__=='__main__':
    if sys.argv[1:2]==['record']:
        stem=sys.argv[2]
        (data/(stem+'.json')).write_text(json.dumps(snapshot(stem),indent=2)+'\n')
    else:
        print(verify())
