"""Bind the sampled mutations to their replay, provider bytes and compiler."""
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


def write(path,rows):
    with path.open('w') as stream:
        writer=csv.DictWriter(stream,fieldnames=rows[0],delimiter='\t',lineterminator='\n')
        writer.writeheader()
        writer.writerows(rows)


def collect(directory):
    rows=[]
    totals=[]
    for unit in (run.here.parent/'SOURCES.txt').read_text().splitlines():
        samples=records(directory/(unit+'.tsv'))
        assert all(r['file']==unit for r in samples)
        counts=Counter(r['result'] for r in samples)
        assert 0<len(samples)<=40 and set(counts)<={'refused','SURVIVED'}
        rows.extend(samples)
        totals.append(dict(file=unit,seeded=len(samples),refused=counts['refused'],
                           timeout=0,equivalent=counts['SURVIVED']))
    write(run.here/'sweep-results.tsv',rows)
    write(run.here/'sweeps.tsv',totals)


def manifest():
    here=run.here
    group=here.parent
    files=[group/'SOURCES.txt',group/'mutation-survivors.tsv',run.root/'oracle/focus.py',
           run.root/'oracle/schema.py',run.root/'shapes/oracle/provider.py']
    files+=list(here.glob('*.lsrk'))
    files+=[here/name for name in ('vectors.txt','run.py','mutations.tsv','faults.py','sweep.py',
                                   'sweep_state.py','recheck.py','provider.py','sweeps.tsv','sweep-results.tsv')]
    files+=[p for p in (run.root/'vendor').rglob('*') if p.is_file()]
    units=(group/'SOURCES.txt').read_text().splitlines()
    files+=[group/name for name in units]
    rows=records(here/'sweep-results.tsv')
    totals=records(here/'sweeps.tsv')
    assert set(units)=={r['file'] for r in totals}=={r['file'] for r in rows}
    for r in totals:
        subset=[v for v in rows if v['file']==r['file']]
        counts=Counter(v['result'] for v in subset)
        assert len(subset)==int(r['seeded']) and int(r['timeout'])==0
        assert counts==Counter(refused=int(r['refused']),SURVIVED=int(r['equivalent']))
    survivors=Counter((r['file'],r['line']) for r in rows if r['result']=='SURVIVED')
    assert survivors==Counter((r['file'],r['line']) for r in records(group/'mutation-survivors.tsv')),survivors
    return dict(compiler_pin=os.environ['K_PIN'],cases=len(rows),
                replay=digest((run.code()+'\n'+run.tests()).encode()),
                inputs={str(p.relative_to(run.root)):digest(p.read_bytes()) for p in sorted(files)})


def verify():
    observed=manifest()
    expected=json.loads((run.here/'sweep-state.json').read_text())
    if observed!=expected:
        changes=[key for key in ('compiler_pin','replay','cases') if observed[key]!=expected[key]]
        a,b=observed['inputs'],expected['inputs']
        changes+=sorted(p for p in a.keys()|b.keys() if a.get(p)!=b.get(p))
        raise SystemExit('Changed mutation inputs: '+', '.join(changes))
    print('Verified',observed['cases'],'sample records and',len(observed['inputs']),'input hashes')
    return records(run.here/'sweeps.tsv')


if __name__=='__main__':
    os.chdir(run.root)
    if sys.argv[1:]==['--record']:
        collect(Path(os.environ['TMPDIR']))
        (run.here/'sweep-state.json').write_text(json.dumps(manifest(),indent=2)+'\n')
    else:
        verify()
