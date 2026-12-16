"""Retain only prior successful runs on the same implementation and test inputs."""
from pathlib import Path
import hashlib,json,csv

shared='vectors.tsv ownership.lsrk guards.py writers.py writers.jsonl patch.py patch.tsv runner.c'.split()
def key(name):
    paths=[Path(name+'.lsrk')]+[Path('oracle')/f for f in shared]
    if name in ('walk','session','region_graph'):
        paths+=sorted(Path('oracle').glob('graph*'))
    if name in ('tx_patch','tx_wake'):paths.append(Path('oracle/writer_fuzz.rs'))
    if name in ('tx_lazy','single','batch','documents'):
        paths+=sorted(Path('oracle').glob('lazy_compare.*'))
    if name=='timers':paths.append(Path('oracle/timer_compare.rs'))
    if name in ('plan_ops','send'):paths.append(Path('oracle/route_compare.rs'))
    if name=='literal':paths.append(Path('oracle/literal_fuzz.rs'))
    if name in ('region_files','lazy_files'):
        paths.extend([Path('../shared/file_map.lsrk'),Path('oracle/'+name+'.rs')])
    tests=Path('oracle/'+name+'_tests.lsrk')
    if tests.exists():paths.append(tests)
    return hashlib.sha256(b''.join(p.read_bytes()+b'\0' for p in paths)).hexdigest()

def required():
    return sorted(p.stem for p in Path('.').glob('*.lsrk') if 'fn web_' in p.read_text())

def plan():
    history=json.loads(Path('oracle/mutation-history.json').read_text())
    retained={k:v for k,v in history.items() if k in required() and v['inputs']==key(k)}
    return retained,sorted(set(required())-set(retained))

def collect(work,names,pin):
    out={}
    for name in names:
        p=work/'mutations'/(name+'.tsv')
        if not p.exists():continue
        with p.open() as f:rows=list(csv.DictReader(f,delimiter='\t',quoting=csv.QUOTE_NONE))
        out[name]=dict(inputs=key(name),compiler_pin=pin,seeded=len(rows),
                       refused=sum(r['result']=='refused' for r in rows),
                       sites=[int(r['line']) for r in rows])
    return out
