"""Keep a sweep only for the very same implementation and frozen fault suite."""
from concurrent.futures import ThreadPoolExecutor
import csv, hashlib, json, os, subprocess, sys, shlex
from pathlib import Path
from replay import replay

def read_rows(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))

def fingerprint(root,name):
    tests,_=replay(root,name)
    h=hashlib.sha256()
    for part in [(root/name).read_bytes(),tests.encode(),(root/'oracle/wasm.js').read_bytes(),
                 (root/'oracle/subset.py').read_bytes()]:
        h.update(len(part).to_bytes(8,'big'))
        h.update(part)
    return h.hexdigest()

def summary(cases):
    return dict(results_sha256=hashlib.sha256(json.dumps(cases,sort_keys=True).encode()).hexdigest(),
                seeded=len(cases),refused=sum(c['result']=='refused' for c in cases),
                survivors=[c['source'] for c in cases if c['result']!='refused'])

def mutate(root,work,files,evidence=None):
    keys=('file','line','was','became')
    reasons={tuple(row[k] for k in keys):row['reason']
             for row in read_rows(root/'mutation-survivors.tsv')}
    table=root/'mutation-results.tsv'
    ledger=root/'mutation-index.json'
    index=json.loads(ledger.read_text()) if ledger.exists() else {}
    previous=read_rows(table) if table.exists() else []
    groups={name:[c for c in previous if c['file']==name] for name in files}
    pin=os.environ.get('K_PIN') or os.environ['LASER_PIN']
    def seed(name):
        digest=fingerprint(root,name)
        rec=index.get(name,{})
        if evidence is not None and rec.get('inputs_sha256')==digest:
            cases=groups[name]
            if not cases or not rec.get('compiler') or not summary(cases).items()<=rec.items():
                raise RuntimeError('inconsistent mutation evidence for '+name)
            return name,rec,cases,True
        path=work/(name+'.tsv')
        path.unlink(missing_ok=True)
        cmd=['kmutate',name,'--root','.','--jobs','1','--seed','1',
             '--out',str(path),'--run','./check.sh fault '+name]
        result=subprocess.run(cmd,cwd=root)
        cases=read_rows(path)
        if not cases or any(c['file']!=name for c in cases) or result.returncode!=int(any(c['result']!='refused' for c in cases)):
            raise RuntimeError(name)
        for c in cases: c.pop('seconds',None)
        return name,dict(command=shlex.join(cmd).replace(str(work),'$WORK'),exit=result.returncode,
                         compiler=pin,inputs_sha256=digest,**summary(cases)),cases,False
    with ThreadPoolExecutor(max_workers=3) as pool:
        for name,record,cases,reused in pool.map(seed,files):
            for c in cases:
                if c['result']=='refused': continue
                key=tuple(c[k] for k in keys)
                if c['result']!='SURVIVED' or not reasons.get(key):
                    raise RuntimeError('unresolved mutation '+str(key))
            print(name,'retained' if reused else 'ran',record['seeded'],record['compiler'])
            if evidence is not None:
                evidence.setdefault('mutations',{})[name]=dict(record,reused=reused)
            groups[name]=cases
            index[name]=record
    names=[s for s in (root/'join.txt').read_text().splitlines() if '/' not in s]
    rows=[]
    for name in names:
        rows.extend(groups[name] if name in groups else [c for c in previous if c['file']==name])
    with table.open('w') as f:
        w=csv.DictWriter(f,fieldnames=rows[0],delimiter='\t',lineterminator='\n')
        w.writeheader()
        w.writerows(rows)
    ledger.write_text(json.dumps({k:index[k] for k in names if k in index},indent=2)+'\n')
    print('refused',sum(c['result']=='refused' for c in rows),'of',len(rows))

if __name__=='__main__':
    root=Path.cwd()
    files=sys.argv[1:] or [s for s in Path('join.txt').read_text().splitlines() if '/' not in s]
    mutate(root,Path(os.environ['CARGO_TARGET_DIR']),files)
