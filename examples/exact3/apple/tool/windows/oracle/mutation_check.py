"""Check the recorded fast Wasm sweeps against the graph and oracle inputs."""
import csv
import json
from pathlib import Path
from sweep import groups, identity, sweep, prepare
import hashlib

def counts(k,force=False):
    folder=Path('oracle/mutations')
    proof=folder/'identity.json'
    old=json.loads(proof.read_text()) if proof.exists() else {}
    rows=[json.loads(r) for r in dict.fromkeys(json.dumps(r) for r in json.loads(Path('oracle/vectors.json').read_text()))]
    targets={n:hashlib.sha256(prepare(k,rows,n).replace('// INSERT',Path(n+'.lsrk').read_text()).encode()).hexdigest() for n in groups}
    # A pre-migration record already binds the byte-exact assembled units.
    # Keep their historic pin. Only changed replay units need a new trial.
    assert old.get('pin',identity(k)['pin'])==identity(k)['pin'], 'compiler pin changed: retain old results separately and run the freeze sweep'
    previous=old.get('targets',{})
    todo=[n for n in groups if force or previous.get(n)!=targets[n]]
    if todo: sweep(todo)
    hashes={n:hashlib.sha256((folder/(n+'.tsv')).read_bytes()).hexdigest() for n in groups}
    for n,h in old.get('results',{}).items():
        if n not in todo: assert hashes[n]==h,n
    stored=dict(**identity(k),targets=targets,results=hashes)
    if not todo and old.get('results'): assert old==stored,'mutation inputs changed'
    exceptions=set()
    notes=Path('mutation-survivors.tsv')
    if notes.exists():
        for row in csv.DictReader(notes.open(),delimiter='\t'):
            assert row['reason']
            exceptions.add(tuple(row[s] for s in ('file','line','was','became')))
    totals={}
    for name in groups:
        rows=list(csv.DictReader((folder/(name+'.tsv')).open(),delimiter='\t',quoting=csv.QUOTE_NONE))
        assert 0<len(rows)<=40
        refused=0
        for r in rows:
            assert r['file']==name+'.lsrk'
            assert Path(r['file']).read_text().splitlines()[int(r['line'])-1].strip()==r['source'].strip()
            if r['result']=='refused':
                refused+=1
            else:
                assert r['result']=='SURVIVED',r
                exceptions.remove(tuple(r[s] for s in ('file','line','was','became')))
        totals[name]=dict(seeded=len(rows),refused=refused,equivalent=len(rows)-refused)
    assert not exceptions
    if old!=stored: proof.write_text(json.dumps(stored,indent=2)+'\n')
    return dict(**stored,command='kmutate --fast Wasm --run Wasm+native --max 40 --jobs 2 for changed units',per_file=totals,
                seeded=sum(x['seeded'] for x in totals.values()),
                refused=sum(x['refused'] for x in totals.values()))
