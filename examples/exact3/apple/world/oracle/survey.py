import csv,os,subprocess
from pathlib import Path
def survey(work, *, collect=False, only=None):
    def table(path):
        with path.open() as f: return list(csv.DictReader(f,delimiter='\t'))
    def key(r): return tuple(r[k] for k in ('file','line','was','became'))
    known={key(r):r['reason'] for r in table(Path('mutation-survivors.tsv'))}
    env=dict(os.environ,AW_ROOT=str(Path.cwd()),AW_SUITE=str(work/'tests.lsrk'))
    summary={}
    for f in sorted(Path().glob('*.lsrk')):
        if f.stem=='types' or (only and f.stem!=only):continue
        tsv=work/(f.stem+'.tsv')
        cmd=['kmutate',f.name,'--root','.','--max','40','--jobs','2','--seed','17',
            '--run','python3 -B oracle/fault.py '+f.name,'--out',str(tsv)]
        if not collect:
            res=subprocess.run(cmd,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            print(res.stdout,flush=True)
            assert '0 timed out' in res.stdout and tsv.exists(),f
        rows=table(tsv)
        assert 0<len(rows)<=40 and all(r['result'] in ('SURVIVED','refused') for r in rows)
        for r in rows:
            assert r['file']==f.name and r['source']==f.read_text().splitlines()[int(r['line'])-1].strip()
        survived=[r for r in rows if r['result']=='SURVIVED']
        summary[f.name]=dict(command=cmd[:-1]+['$WORK/'+tsv.name],seeded=len(rows),refused=len(rows)-len(survived),
            equivalent=sum(key(r) in known for r in survived),
            unresolved=[r for r in survived if key(r) not in known])
    return summary
