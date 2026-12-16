"""Bind the per-file results to their own inputs. A historical sample
retains the generating commit as well as the current verification digest."""
import csv,hashlib,json,os
from pathlib import Path

manifest=Path('oracle/sweeps.json')
table=Path('oracle/mutations.tsv')
extras={'branches','response','pixel','catalogue'}
def digest(data):
    return hashlib.sha256(data).hexdigest()

def inputs(name):
    files=[Path(name+'.lsrk'),Path('../oracle/wasm.js'),Path('../types.lsrk'),
           *Path('vendor').glob('*/*.lsrk')]
    # Only the catalogue joins the scene tier provider.
    if name!='catalogue': files.remove(Path('vendor/scene/tier.lsrk'))
    files.extend(Path('../shared/'+n+'.lsrk') for n in ['hooks','reorder','revisions'])
    if name=='render':
        files.extend(Path('oracle')/n for n in ['renderquick.py','render.py','program.py','vectors.txt','document.py'])
        files.extend(Path(n+'.lsrk') for n in ['probe','row','admission','forest','geometry','observation','visitor',
            'hit','offsets','held','handoff','visibility','paint','document'])
    elif name in extras:
        files.extend([Path('oracle/quick.py'),Path('oracle/extra.py')])
        if name=='catalogue': files.extend([Path('admission.lsrk'),Path('oracle/catalogue.lsrk')])
        if name=='branches': files.append(Path('branch.lsrk'))
    else:
        files.extend(Path('oracle')/n for n in ['mutant.py','program.py','replay.py','private.lsrk','vectors.txt','document.py'])
        files.append(Path('row.lsrk'))
    audit=Path('oracle/audit')/(name+'.lsrk')
    if audit.is_file():
        files.extend([audit,Path('oracle/regressions.py'),Path('oracle/mutate.py')])
        if name!='pixel':
            files.append(Path('oracle/fast.py'))
            files.extend(Path(s+'.lsrk') for s in ('admission','forest','geometry','observation','visitor',
                'hit','offsets','held','handoff','visibility','paint'))
    return sorted(set(files))

def fingerprint(name,archived=None):
    pin=os.environ['K_PIN']
    data={str(p):digest(p.read_bytes()) for p in inputs(name)}
    if name in extras:
        import extra,inspect
        data['oracle/extra.py']=digest((inspect.getsource(getattr(extra,name))+inspect.getsource(extra.source)).encode())
    if archived and 'sample_fast_sha256' in archived:
        data['oracle/fast.py']=archived['sample_fast_sha256']
    elif archived:
        data['vendor/scene/pixel_grid.lsrk']=archived['archived_grid_sha256']
        if 'oracle/mutant.py' in data:
            data['oracle/mutant.py']=archived['archived_mutant_sha256']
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
    def key(r): return tuple(r[k] for k in ('file','line','was','became'))
    with Path('mutation-survivors.tsv').open() as f:
        reasons=list(csv.DictReader(f,delimiter='\t'))
    assert all(r['reason'].strip() for r in reasons)
    assert all(r['result'] in ('refused','SURVIVED') for r in trials)
    assert {key(r) for r in trials if r['result']=='SURVIVED'}=={key(r) for r in reasons}
    for name,item in records.items():
        if 'checkout_inputs' in item:
            assert fingerprint(name,item)['inputs']==item['inputs'],name
        for field,value in fingerprint(name).items():
            # A vendor refresh invalidates the old build, not the history.
            # Never count an archived sample as a new behavioural run.
            expected=item['checkout_inputs'] if field=='inputs' and 'checkout_inputs' in item else item[field]
            assert value==expected,f'{name} changed {field}: sweep this file'
    assert sum(x['trials'] for x in records.values())==len(trials)
    current=[r for r in trials if 'origin' not in records[Path(r['file']).stem]]
    return dict(files=len(records),trials=len(trials),refused=sum(r['result']=='refused' for r in trials),
                historical=sum('origin' in r for r in records.values()),current_trials=len(current),
                current_refused=sum(r['result']=='refused' for r in current))
