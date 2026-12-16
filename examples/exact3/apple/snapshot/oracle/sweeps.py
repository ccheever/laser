"""Bind the per-file results to their own inputs. A historical sample
retains the generating commit as well as the current verification digest."""
import csv,hashlib,json,os
from pathlib import Path

manifest=Path('oracle/sweeps.json')
table=Path('oracle/mutations.tsv')
extras={'branches','response','pixel'}
def digest(data):
    return hashlib.sha256(data).hexdigest()

def inputs(name):
    files=[Path(name+'.lsrk'),Path('../oracle/wasm.js'),Path('../types.lsrk'),
           *Path('vendor').glob('*/*.lsrk')]
    files.extend(Path('../shared/'+n+'.lsrk') for n in ['hooks','reorder','revisions'])
    if name=='render':
        files.extend(Path('oracle')/n for n in ['renderquick.py','render.py','program.py','vectors.txt','document.py'])
        files.extend(Path(n+'.lsrk') for n in ['probe','row','admission','forest','geometry','observation','visitor',
            'hit','offsets','held','handoff','visibility','paint','document'])
    elif name in extras:
        files.extend([Path('oracle/quick.py'),Path('oracle/extra.py')])
        if name=='branches': files.append(Path('branch.lsrk'))
    else:
        files.extend(Path('oracle')/n for n in ['mutant.py','program.py','replay.py','private.lsrk','vectors.txt','document.py'])
        files.append(Path('row.lsrk'))
    return sorted(set(files))

def fingerprint(name):
    pin=os.environ['K_PIN']
    data={str(p):digest(p.read_bytes()) for p in inputs(name)}
    if name in extras:
        import extra,inspect
        data['oracle/extra.py']=digest((inspect.getsource(getattr(extra,name))+inspect.getsource(extra.source)).encode())
    lines=[line for line in table.read_text().splitlines() if line.startswith(name+'.lsrk\t')]
    assert lines,name
    return dict(compiler=pin,inputs=digest(json.dumps(data,sort_keys=True).encode()),
                result=digest('\n'.join(lines).encode()),trials=len(lines))

def update(names):
    records=json.loads(manifest.read_text())
    for name in names: records[name]=fingerprint(name)
    manifest.write_text(json.dumps(records,indent=2,sort_keys=True)+'\n')

def verify():
    records=json.loads(manifest.read_text())
    names={p.stem for p in Path('.').glob('*.lsrk') if p.stem not in ('branch','probe')}
    assert names==set(records),names^set(records)
    with table.open() as f: trials=list(csv.DictReader(f,delimiter='\t'))
    for name,item in records.items():
        for field,value in fingerprint(name).items():
            assert value==item[field],f'{name} changed {field}: sweep this file'
    assert sum(x['trials'] for x in records.values())==len(trials)
    return dict(files=len(records),trials=len(trials),refused=sum(r['result']=='refused' for r in trials),
                historical=sum('origin' in r for r in records.values()))
