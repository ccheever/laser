"""Verify the sampled fault ledger and detect drift in its replay inputs."""
from collections import Counter
import csv
import hashlib
import json
import os
from pathlib import Path
import sys
import run


def digest(data):
    return hashlib.sha256(data).hexdigest()


def records(path):
    with path.open() as stream:
        return list(csv.DictReader(stream,delimiter='\t'))


def manifest():
    here=run.here
    group=here.parent
    files=[here/'sweep-archive.json',here/'sweep-prior.json',here/'sweep-ownership.json',group/'SOURCES.txt',group/'mutation-survivors.tsv',run.root/'oracle/focus.py']
    files+=list(here.glob('*.lsrk'))
    files+=[here/name for name in ('vectors.txt','run.py','mutations.tsv','faults.py',
                                    'sweeps.tsv','sweep-results.tsv')]
    # Include the bytes of every vendor file and the actual shared
    # declarations that reach this group after the lead's focus pass.
    files+=[p for p in (run.root/'vendor').rglob('*') if p.is_file()]
    units=(group/'SOURCES.txt').read_text().splitlines()
    files+=[group/name for name in units]
    rows=records(here/'sweep-results.tsv')
    totals=records(here/'sweeps.tsv')
    assert set(units)=={r['file'] for r in totals}=={Path(r['file']).name for r in rows}
    for r in totals:
        subset=[v for v in rows if Path(v['file']).name==r['file']]
        counts=Counter(v['result'] for v in subset)
        assert len(subset)==int(r['seeded']) and int(r['timeout'])==0
        assert counts==+Counter(refused=int(r['refused']),SURVIVED=int(r['equivalent']))
    survivors=Counter((Path(r['file']).name,r['line']) for r in rows if r['result']=='SURVIVED')
    assert survivors==Counter((r['file'],r['line']) for r in records(group/'mutation-survivors.tsv'))
    prior=json.loads((here/'sweep-prior.json').read_text())
    previous=json.loads((here/'sweep-ownership.json').read_text())
    assert previous['inputs']['environment/oracle/sweep-prior.json']==digest((here/'sweep-prior.json').read_bytes())
    archive=json.loads((here/'sweep-archive.json').read_text())
    for name in set(units)-{'readers.lsrk','callbacks.lsrk'}:
        assert archive['inputs']['environment/'+name]==digest((group/name).read_bytes())
        if name in ('snapshot.lsrk','cells.lsrk'): continue
        source=digest((group/name).read_bytes())
        assert previous['inputs']['environment/'+name]==source
        if name not in ('env.lsrk','project.lsrk'):
            assert prior['inputs']['environment/'+name]==source
    return dict(compiler_pin=os.environ['K_PIN'],cases=len(rows),
                replay=digest((run.code()+'\n'+run.tests()).encode()),
                inputs={str(p.relative_to(run.root)):digest(p.read_bytes()) for p in sorted(files)})


if __name__=='__main__':
    state=run.here/'sweep-state.json'
    observed=manifest()
    if sys.argv[1:]==['--record']:
        state.write_text(json.dumps(observed,indent=2)+'\n')
    else:
        expected=json.loads(state.read_text())
        if observed!=expected:
            changes=[key for key in ('compiler_pin','replay','cases') if observed[key]!=expected[key]]
            a,b=observed['inputs'],expected['inputs']
            changes+=sorted(p for p in a.keys()|b.keys() if a.get(p)!=b.get(p))
            raise SystemExit('Changed mutation inputs: '+', '.join(changes))
        print('Verified',observed['cases'],'sample records and',len(observed['inputs']),'input hashes')
