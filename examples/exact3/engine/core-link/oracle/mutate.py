"""Run kmutate in copies. Each test rejoins the copy and uses frozen Rust answers."""
from concurrent.futures import ThreadPoolExecutor
import csv, os, subprocess, sys, shlex
from pathlib import Path

def mutate(root,work,files,evidence=None):
    with (root/'coverage.csv').open() as f:
        complete={name for row in csv.DictReader(f) if row['status']=='complete'
                  for name in row['k_paths'].split()}
    with (root/'mutation-survivors.tsv').open() as f:
        reasons={tuple(row[k] for k in ('file','line','was','became')):row['reason']
                 for row in csv.DictReader(f,delimiter='\t')}
    def seed(name):
        path=work/(name+'.tsv')
        path.unlink(missing_ok=True)
        cmd=['kmutate',name,'--root','.','--jobs','1','--seed','1',
             '--out',str(path),'--run','./check.sh fault '+name]
        if name not in complete: cmd+=['--max','4']
        result=subprocess.run(cmd,cwd=root)
        with path.open() as f:
            cases=list(csv.DictReader(f,delimiter='\t'))
        if not cases or (result.returncode and all(c['result']=='refused' for c in cases)):
            raise RuntimeError(name)
        for c in cases: c.pop('seconds',None)
        return dict(command=shlex.join(cmd).replace(str(work),'$WORK'),exit=result.returncode,
                    seeded=len(cases),refused=sum(c['result']=='refused' for c in cases),
                    survivors=[c['source'] for c in cases if c['result']!='refused']),cases
    rows=[]
    with ThreadPoolExecutor(max_workers=3) as pool:
        for record,cases in pool.map(seed,files):
            if evidence is not None: evidence['rungs']['2'].append(record)
            rows.extend(cases)
    with (root/'mutation-results.tsv').open('w') as f:
        w=csv.DictWriter(f,fieldnames=rows[0],delimiter='\t',lineterminator='\n')
        w.writeheader()
        w.writerows(rows)
    print('refused',sum(c['result']=='refused' for c in rows),'of',len(rows))
    for c in rows:
        if c['result']=='refused': continue
        key=tuple(c[k] for k in ('file','line','was','became'))
        if c['result']!='SURVIVED' or not reasons.get(key): raise RuntimeError('unresolved mutation '+str(key))
if __name__=='__main__':
    root=Path.cwd()
    files=sys.argv[1:] or [s for s in Path('join.txt').read_text().splitlines() if '/' not in s]
    mutate(root,Path(os.environ['CARGO_TARGET_DIR']),files)
