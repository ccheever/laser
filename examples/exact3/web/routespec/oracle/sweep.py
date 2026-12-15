import os,sys,subprocess
from pathlib import Path
work=Path(os.environ['TMPDIR'])
os.environ['ROUTESPEC_ROOT']=str(Path.cwd())
os.environ['ROUTESPEC_LIB']=str(work/'joined')
for name in sys.argv[1:] or sorted(str(p) for p in Path('.').glob('*.lsrk')):
    cmd='python3 -B oracle/mutant.py '+name
    if os.environ.get('LANE_ROOT'):
        cmd='bash -c \'source "$LANE_ROOT/lane-env.sh" && '+cmd+"'"
    print(name,flush=True)
    subprocess.run(['kmutate',name,'--root','.','--run',cmd,'--max',os.getenv('ROUTESPEC_MUTATIONS','1'),'--seed','1212','--out',work/(name+'.tsv')],check=True)
