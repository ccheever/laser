"""Check the recorded fast Wasm sweeps against the graph and oracle inputs."""
import csv
import json
from pathlib import Path
from sweep import groups, identity, sweep, prepare
import hashlib

def counts(k,force=False):
    folder=Path('oracle/mutations')
    proof=folder/'identity.json'
    if force or not proof.exists() or json.loads(proof.read_text())['sha256']!=identity(k)['sha256']:
        rows=[json.loads(r) for r in dict.fromkeys(json.dumps(r) for r in json.loads(Path('oracle/vectors.json').read_text()))]
        targets={n:hashlib.sha256(prepare(k,rows,n).replace('// INSERT',Path(n+'.lsrk').read_text()).encode()).hexdigest() for n in groups}
        previous=json.loads(proof.read_text()).get('targets',{}) if proof.exists() else {}
        todo=[n for n in groups if force or previous.get(n)!=targets[n]]
        sweep(todo)
        proof.write_text(json.dumps(dict(**identity(k),targets=targets),indent=2)+'\n')
    stored=json.loads(proof.read_text())
    assert stored['sha256']==identity(k)['sha256']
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
    return dict(**stored,command='python3 -B oracle/sweep.py all',per_file=totals,
                seeded=sum(x['seeded'] for x in totals.values()),
                refused=sum(x['refused'] for x in totals.values()))
