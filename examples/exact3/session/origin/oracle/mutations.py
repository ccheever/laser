import os, subprocess, json, shutil, tempfile, sys
from pathlib import Path
from render import replay
from stage import assemble

def mutant():
    env=os.environ
    with tempfile.TemporaryDirectory(dir=env['TMPDIR']) as d:
        w=Path(d)
        (w/'mutant.lsrk').write_text(assemble(w)+replay())
        r=subprocess.run([env['LASER'],'test','mutant.lsrk','--json'],cwd=w,text=True,stdout=subprocess.PIPE)
        result=json.loads(r.stdout)
        assert r.returncode==0 and result['ok'] and result['passed']>0 and result['entries'][0]['status']=='complete'

def sample(work,names):
    env=dict(os.environ,SES_ORIGIN_GROUPS=str(Path('..').resolve()))
    for name in names:
        cmd=['kmutate',name+'.lsrk','--root','.','--max','3','--run','./check.sh mutant','--timeout','900','--out',str(work/(name+'.tsv'))]
        (work/(name+'.tsv')).unlink(missing_ok=True)
        print(' '.join(cmd),flush=True)
        r=subprocess.run(cmd,env=env,capture_output=True,text=True)
        (work/(name+'.log')).write_text(r.stdout+r.stderr)
        print(r.returncode,r.stdout[-650:],r.stderr[-500:],flush=True)

if __name__=='__main__':
    if sys.argv[1:] == ['mutant']: mutant()
    else: sample(Path(os.environ['TMPDIR']),sys.argv[1:])

def sweep(work):
    names=[p.stem for p in sorted(Path('.').glob('*.lsrk'))]
    sample(work,names)
    return summarize(work,names)

def summarize(work,names):
    import csv
    data=[]
    for name in names:
        with (work/(name+'.tsv')).open() as f:
            trials=list(csv.DictReader(f,delimiter='\t'))
            lines=Path(name+'.lsrk').read_text().splitlines()
            assert len(trials)==3 and all(row['source']==lines[int(row['line'])-1].strip() for row in trials),name
            data.extend(trials)
    Path('mutations.tsv').write_text('\t'.join(data[0])+'\n'+''.join('\t'.join(row.values())+'\n' for row in data))
    return dict(command="kmutate FILE.lsrk --root . --max 3 --run './check.sh mutant' --timeout 900",
                files=names,total=len(data),refused=sum(r['result']=='refused' for r in data),
                ok=len(data)==3*len(names) and all(row['result']=='refused' for row in data))
