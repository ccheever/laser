"""Keep a sweep only for the very same implementation and frozen fault suite."""
import csv, hashlib, json, os, subprocess, sys, shlex
from pathlib import Path
from replay import replay

def read_rows(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))

def fingerprint(root,name):
    # --fast uses the focused replay. --run uses the entire frozen suite.
    # Include all input bytes, including shared declarations and provider
    # selection scripts, even when subset() omits an unused definition.
    h=hashlib.sha256()
    def add(part):
        h.update(len(part).to_bytes(8,'big'))
        h.update(part)
    add((os.environ.get('K_PIN') or os.environ['LASER_PIN']).encode())
    add(name.encode())
    paths={root/s for s in (root/'join.txt').read_text().splitlines()}
    paths.update((root/'vendor').rglob('*.lsrk'))
    paths.update((root/'oracle/edges').glob('*.lsrk'))
    paths.update(root/s for s in ('join.txt','check.sh','oracle/vectors.jsonl',
        'oracle/refusals.lsrk','oracle/mutate.py','oracle/check.py','oracle/wasm.js',
        'oracle/replay.py','oracle/providers.py','oracle/cli.py','oracle/subset.py'))
    for path in sorted(paths):
        add(str(path.relative_to(root)).encode())
        add(path.read_bytes())
    add(replay(root,name)[0].encode())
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
        if rec.get('compiler')==pin and rec.get('inputs_sha256')==digest:
            cases=groups[name]
            if not cases or not rec.get('compiler') or not summary(cases).items()<=rec.items():
                raise RuntimeError('inconsistent mutation evidence for '+name)
            return name,rec,cases,True
        path=work/(name+'.tsv')
        path.unlink(missing_ok=True)
        cmd=['kmutate',name,'--root','.','--max','40','--jobs','2','--seed','1',
             '--out',str(path),'--fast','./check.sh fault '+name,'--run','./check.sh fault']
        result=subprocess.run(cmd,cwd=root)
        if not path.is_file() or fingerprint(root,name)!=digest:
            raise RuntimeError('incomplete sweep or changed inputs for '+name)
        cases=read_rows(path)
        if not cases or any(c['file']!=name for c in cases) or result.returncode!=int(any(c['result']!='refused' for c in cases)):
            raise RuntimeError(name)
        for c in cases: c.pop('seconds',None)
        return name,dict(command=shlex.join(cmd).replace(str(work),'$WORK'),exit=result.returncode,
                         compiler=pin,inputs_sha256=digest,**summary(cases)),cases,False
    # Persist one completed file at a time in case a later group needs work.
    for file in files:
        name,record,cases,reused=seed(file)
        for c in cases:
            if c['result']=='refused': continue
            key=tuple(c[k] for k in keys)
            if c['result']!='SURVIVED' or not reasons.get(key):
                raise RuntimeError('unresolved mutation '+str(key))
        print(name,'retained' if reused else 'ran',record['seeded'],record['compiler'],flush=True)
        if evidence is not None:
            evidence.setdefault('mutations',{})[name]=dict(record,reused=reused)
        groups[name]=cases
        index[name]=record
        if not reused:
            save(root,index,groups,previous)
    print('refused',sum(c['result']=='refused' for group in groups.values() for c in group),
          'of',sum(map(len,groups.values())))

def save(root,index,groups,previous):
    table=root/'mutation-results.tsv'
    ledger=root/'mutation-index.json'
    names=[s for s in (root/'join.txt').read_text().splitlines() if '/' not in s]
    rows=[]
    for name in names:
        rows.extend(groups[name] if name in groups else [c for c in previous if c['file']==name])
    with table.open('w') as f:
        w=csv.DictWriter(f,fieldnames=rows[0],delimiter='\t',lineterminator='\n')
        w.writeheader()
        w.writerows(rows)
    ledger.write_text(json.dumps({k:index[k] for k in names if k in index},indent=2)+'\n')


if __name__=='__main__':
    root=Path.cwd()
    files=sys.argv[1:] or [s for s in Path('join.txt').read_text().splitlines() if '/' not in s]
    pin=os.environ.get('K_PIN') or os.environ['LASER_PIN']
    if 'git='+pin not in subprocess.check_output([os.environ['LASER'],'--version'],text=True).split():
        raise RuntimeError('compiler differs from environment pin')
    work=Path(os.environ['CARGO_TARGET_DIR'])
    work.mkdir(parents=True,exist_ok=True)
    mutate(root,work,files)
