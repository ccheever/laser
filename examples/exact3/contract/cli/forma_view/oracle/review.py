"""Keep each implementation and its sampled mutation evidence together."""
import csv
from pathlib import Path as P
import hashlib,json,os
from sweep import fingerprint

def manifest():
    paths=[P('oracle/'+x) for x in ('sweep.py','stage.py','refusals.py','vectors.jsonl','wasm.mjs')]
    paths+=list(P('vendor').rglob('*'))+list(P('oracle/mutations').glob('*.tsv'))
    return dict(pin=os.environ['K_PIN'],sha256={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(paths) if p.is_file()})


def audit():
    assert json.loads(P('oracle/mutations/inputs.json').read_text())==manifest(),'check mutation inputs and pin'
    modules=[P(f).stem for f in P('sources.txt').read_text().splitlines()
             if 'fn ' in P(f).read_text()]
    results={}
    alive=set()
    for name in modules:
        path=P('oracle/mutations')/(name+'.tsv')
        assert path.with_suffix('.sha256').read_text().strip()==fingerprint(name),name
        rows=list(csv.DictReader(path.open(),delimiter='\t'))
        assert len(rows)==40
        assert all(r['result'] in ('refused','SURVIVED') for r in rows)
        refused=sum(r['result']=='refused' for r in rows)
        results[name]=dict(seeded=len(rows),refused=refused,survived=len(rows)-refused)
        for row in rows:
            if row['result']=='SURVIVED':
                alive.add(tuple(row[k] for k in ('file','line','was','became')))
    notes=list(csv.reader(P('mutation-survivors.tsv').open(),delimiter='\t'))[1:]
    documented={tuple(r[:4]) for r in notes if len(r)==5 and r[4]}
    assert documented==alive,(alive-documented,documented-alive)
    return dict(pin=os.environ['K_PIN'],hashes='oracle/mutations/inputs.json',command="kmutate NAME.lsrk --root . --max 40 --jobs 2 --run 'python3 -B oracle/sweep.py run NAME' --out oracle/mutations/NAME.tsv",
                modules=results,seeded=40*len(modules),refused=sum(r['refused'] for r in results.values()),
                survivors=sum(r['survived'] for r in results.values()),review='mutation-survivors.tsv')
