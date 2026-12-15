import os,csv,subprocess
from pathlib import Path

def command(name):
    count=40 if name in ['margin','advice'] else 12
    return ['kmutate',name+'.lsrk','--root','.','--run','python3 -B oracle/mutant.py','--max',str(count),'--jobs','2']

def seed(name,work):
    env=dict(os.environ,FAULT=name,CP_SCHEMA=str(Path('../types.lsrk').resolve()))
    path=work/(name+'.tsv')
    path.unlink(missing_ok=True)
    r=subprocess.run(command(name)+['--out',str(path)],env=env)
    if r.returncode not in (0,1) or not path.exists():raise RuntimeError(name)
    return r.returncode

def results(name,path):
    with path.open() as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    with Path('mutation-survivors.tsv').open() as f:
        known=list(csv.DictReader(f,delimiter='\t'))
    survivors=[x for x in rows if x['result']=='SURVIVED']
    refused=sum(x['result']=='refused' for x in rows)
    unaccounted=[x for x in survivors if not any(all(k[field]==x[field] for field in ('file','line','was','became')) for k in known)]
    if not rows or len(survivors)+refused!=len(rows) or unaccounted:
        raise ValueError((name,unaccounted))
    return dict(file=name+'.lsrk',tried=len(rows),refused=refused,equivalent=len(survivors))
