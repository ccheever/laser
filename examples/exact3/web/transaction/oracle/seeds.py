"""Keep provenance for unchanged files. Sweep only changed inputs."""
from pathlib import Path
import csv,hashlib,json,os,re,subprocess
import audit,focus

ledger=Path('oracle/mutation-results.json')

def required():
    return sorted(p.stem for p in Path('.').glob('*.lsrk')
                  if re.search(r'(?m)^(?:pub )?fn ',p.read_text()))

def keys(source,tests):
    types=Path(os.environ.get('WEB_TYPES','../types.lsrk')).resolve()
    paths={str(p):p for p in [Path('order'),Path('check.sh'),*Path('.').glob('*.lsrk'),
          *Path('vendor').rglob('*'),*Path('oracle').glob('*.lsrk'),
          *(Path('oracle')/name for name in ['check.py','focus.py','seeds.py','audit.py',
            'patch.py','writers.py','guards.py','graph.py','runner.c','mutant.sh','mutations.sh',
            'patch.tsv','graph.jsonl','vectors.tsv','writers.jsonl'])]
          if p.is_file() and '__pycache__' not in p.parts and p.suffix!='.pyc'}
    paths['../types.lsrk']=types
    paths['../shared/file_map.lsrk']=types.parent/'shared/file_map.lsrk'
    digest=hashlib.sha256(os.environ['K_PIN'].encode()+b'\0')
    for name,path in sorted(paths.items()):
        digest.update(name.encode()+b'\0'+hashlib.sha256(path.read_bytes()).digest())
    # The fallback probe reads the entire replay. Include it as well as
    # the exact subset the fast stage uses.
    digest.update(source.encode()+b'\0'+tests.encode())
    return {n:hashlib.sha256(digest.digest()+n.encode()+b'\0'+focus.select(source,tests,n).encode()).hexdigest()
            for n in required()}

def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t',quoting=csv.QUOTE_NONE))

def exceptions(name):
    return sorted([int(r['line']),r['was'],r['became']] for r in rows(Path('mutation-survivors.tsv'))
                  if r['file']==name+'.lsrk' and r['reason'].strip())

def collect(work,name,log,code,key):
    lines=rows(work/'mutations'/(name+'.tsv'))
    assert all(r['file']==name+'.lsrk' and r['result'] in ('refused','SURVIVED') for r in lines)
    survivors=sorted([int(r['line']),r['was'],r['became']] for r in lines if r['result']=='SURVIVED')
    if survivors!=exceptions(name):raise ValueError((name,'review survivors',survivors))
    total=int(re.search(r'(\d+) possible faults, trying ',log)[1])
    refusal=len(lines)-len(survivors)
    assert len(lines)==min(40,total)>0 and code==int(bool(survivors))
    assert 'unchanged copy passed' in log
    assert f'{len(lines)} seeded, {refusal} refused, 0 timed out, {len(survivors)} SURVIVED' in log
    fast=int(re.search(r'fast command refused (\d+)',log)[1])
    return dict(inputs=key,compiler_pin=os.environ['K_PIN'],seeded=len(lines),refused=refusal,
                sites=[int(r['line']) for r in lines],equivalent=survivors,fast=fast,possible=total)

def verify(work,source,tests):
    old=json.loads(ledger.read_text()) if ledger.exists() else {}
    current=keys(source,tests)
    results={}
    changed=[]
    for name,key in current.items():
        rec=old.get(name,{})
        if rec.get('verified_inputs',rec.get('inputs'))!=key or rec.get('compiler_pin')!=os.environ['K_PIN']:
            changed.append(name)
            proc=subprocess.run(['bash','oracle/mutations.sh',name],stdout=subprocess.PIPE,
                                stderr=subprocess.STDOUT,text=True)
            print(proc.stdout,flush=True)
            rec=collect(work,name,proc.stdout,proc.returncode,key)
            rec['audit']=audit.probe([name])
        assert rec['seeded']==len(rec['sites'])==rec['refused']+len(exceptions(name))>0
        assert rec.get('equivalent',[])==exceptions(name)
        assert set(rec['audit'])=={n for n,(f,_,_) in audit.edits.items() if f==name}
        assert all(rec['audit'].values())
        results[name]=rec
    if changed:
        if current!=keys(source,tests):raise ValueError('mutation inputs changed during sweep')
        ledger.write_text(json.dumps(results,indent=2,sort_keys=True)+'\n')
    return dict(mutation_seed=1,mutation_rerun=changed,mutation_retained=sorted(set(results)-set(changed)),
                mutations=results,audit_refused_cases={k:v for r in results.values() for k,v in r['audit'].items()})
