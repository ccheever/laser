import csv,os,subprocess,shutil
from pathlib import Path
def survey(work):
    def table(path):
        with path.open() as f: return list(csv.DictReader(f,delimiter='\t'))
    def key(r): return tuple(r[k] for k in ('file','line','was','became'))
    known={key(r):r['reason'] for r in table(Path('mutation-survivors.tsv'))}
    env=dict(os.environ,AW_ROOT=str(Path.cwd()),AW_SUITE=str(work/'tests.lsrk'))
    # kmutate copies the entire root per sample. Keep only the build inputs.
    root=work/'mutants'
    if root.exists(): shutil.rmtree(root)
    inputs=[Path(s+'.lsrk') for s in Path('modules').read_text().split()]
    for f in inputs+[Path('modules'),Path('oracle/fault.py'),Path('oracle/join.py')]:
        dst=root/f
        dst.parent.mkdir(parents=True,exist_ok=True)
        shutil.copyfile(f,dst)
    summary={}
    for f in sorted(Path().glob('*.lsrk')):
        if f.stem=='types':continue
        tsv=work/(f.stem+'.tsv')
        cmd=['kmutate',f.name,'--root','.','--max','40','--jobs','2','--seed','17',
            '--run','python3 -B oracle/fault.py '+f.name,'--out',str(tsv)]
        tsv.unlink(missing_ok=True)
        res=subprocess.run(cmd,cwd=root,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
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
