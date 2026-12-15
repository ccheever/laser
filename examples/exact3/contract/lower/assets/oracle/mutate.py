"""Stage one self-contained mutation root, including committed vector replays."""
from check import work,src,replay,oracle
from join import shared,read,parts
import csv,os,shutil,subprocess,sys
root=work/'mutations'
root.mkdir(exist_ok=True)
os.environ["TMPDIR"]=str(root)
inputs=[x for x in parts if '/' not in x]
(root/'prefix').write_text('\n'.join(read(x) for x in shared+parts if x not in inputs))
(root/'tests').write_text(replay((oracle/'vectors.tsv').read_text())[0])
for x in inputs:
    shutil.copy(src/x,root/x)
# kmutate copies the given directory into a temporary directory.
os.environ['TMPDIR']=str(work)
command='if test -f "$LANE_ROOT/lane-env.sh"; then . "$LANE_ROOT/lane-env.sh"; fi; cat prefix '+' '.join(inputs)+' tests > fault.lsrk && "$LASER" test fault.lsrk'
def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t'))

allowed={(x['file'],x['line'],x['fault']) for x in rows(src/'mutation-survivors.tsv')}
failures=[]
for x in sys.argv[1:] or inputs:
    assert x in inputs
    result=work/(x+'.tsv')
    result.unlink(missing_ok=True)
    cmd=['kmutate',x,'--root','.', '--max',os.getenv('ASSET_MUTATIONS','2'),'--seed','1','--out',str(work/(x+'.tsv')),'--run',command]
    p=subprocess.run(cmd,cwd=root,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/(x+'.log')).write_text(p.stdout)
    print(x,p.returncode,p.stdout[-480:],flush=True)
    if p.returncode not in [0,1] or not result.is_file():
        sys.exit('mutation check failed')
    trials=rows(result)
    assert len(trials)==int(os.getenv('ASSET_MUTATIONS','2'))
    for trial in trials:
        fault=trial['was']+' to '+trial['became']
        if trial['result']=='refused': continue
        if trial['result']=='SURVIVED' and (x,trial['line'],fault) in allowed: continue
        failures.append((x,trial['line'],fault,trial['result']))
if failures: sys.exit(str(failures))
