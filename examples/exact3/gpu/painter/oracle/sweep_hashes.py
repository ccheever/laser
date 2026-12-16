"""Fingerprint actual mutation units and keep older sweeps distinctly labelled."""
from collections import Counter, defaultdict
from hashlib import sha256
from pathlib import Path
import json, os
import boundaries, mutations as m

manifest=Path('oracle/mutation-inputs.json')
raw=Path('oracle/kmutate.tsv')
table=Path('oracle/mutation-counts.csv')
reasons=Path('mutation-survivors.tsv')

def digest(data):
    return sha256(data).hexdigest()

def files(paths):
    return digest(json.dumps({str(p):digest(p.read_bytes()) for p in paths if p.is_file()},
                             sort_keys=True).encode())

def inputs():
    # Keep both the dependency tree and the actual reachable programs.
    # A change in the focus algorithm itself must also invalidate the record.
    scripts=[Path('oracle',n+'.py') for n in
             'artifacts boundaries copies driver engine exgl fast mathlib mutations replay'.split()]
    shared=files([*scripts,*Path('.').glob('*.lsrk'),*Path('vendor').rglob('*'),
                  *Path('wgsl').glob('*'),*Path('oracle').glob('*replay.lsrk'),
                  *Path('oracle/boundaries').glob('*.lsrk'),
                  *(Path('oracle',n+'.txt') for n in 'vectors geometry engine driver copies exgl'.split())])
    rows=defaultdict(list)
    for row in raw.read_text().splitlines()[1:]:
        rows[row.split('\t')[0]].append(row)
    result={}
    for path in sorted(Path('.').glob('*.lsrk')):
        name=path.stem
        suite=m.suite(name)
        extra=boundaries.extra(name)+(boundaries.extra('audit') if name in ('blur','turn') else '')
        record=dict(source=digest(path.read_bytes()),shared=shared,
                    program=digest(m.focus(suite+extra)[0].encode()),
                    results=digest(('\n'.join(rows[path.name])+'\n').encode()))
        if Path('oracle/fast.py').exists():
            record['fast']=digest(m.focus(suite)[0].encode())
        result[path.name]=record
    return result

def current():
    data=inputs()
    counts=defaultdict(Counter)
    survived=Counter()
    for line in raw.read_text().splitlines()[1:]:
        file,num,_,old,new,out,_,_=line.split('\t',7)
        assert file in data
        counts[file][out]+=1
        if out=='SURVIVED': survived[file,num,old,new]+=1
    assert survived==Counter(tuple(line.split('\t')[:4]) for line in reasons.read_text().splitlines()[1:])
    pins={}
    for row in table.read_text().splitlines()[1:]:
        file,n,no,timeout,yes,pin=row.split(',')
        assert file not in pins and int(n)==int(no)+int(yes)<=40 and int(timeout)==0
        assert counts[file]==Counter(refused=int(no),SURVIVED=int(yes)),file
        pins[file]=pin
    assert pins.keys()==data.keys()
    return dict(checkout=data,pins=pins,tables=files([raw,table,reasons]))

def verify():
    recorded=json.loads(manifest.read_text())
    actual=current()
    assert recorded['current']==actual,'Sweep inputs or outcomes changed'
    history=recorded['retained']
    assert history.keys()<=actual['checkout'].keys()
    for name,row in actual['checkout'].items():
        if name in history:
            previous=history[name]
            for field in ('source','results'):
                assert previous[field]==row[field],(name,field)
            assert previous['pin']==actual['pins'][name]
        else:
            assert actual['pins'][name]==os.environ['K_PIN'],name
    return dict(sha256=digest(manifest.read_bytes()),retained=len(history),
                refreshed=sorted(actual['checkout'].keys()-history.keys()))

if __name__=='__main__':
    print(verify())
