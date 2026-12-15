from pathlib import Path
from join import src,library,parts
import os,sys,subprocess
def mutations(work,selected):
    work.mkdir(exist_ok=True,parents=True)
    os.environ['TERM_MUTATION_WORK']=str(work)
    os.environ['TMPDIR']=str(work)
    (work/'prefix').write_text(library()[:-len(library(True))])
    cmd='python3 -B oracle/fault.py'
    if os.environ.get('LANE_ROOT'):cmd='source "$LANE_ROOT/lane-env.sh" && '+cmd
    for file in selected or parts:
        path=work/(file+'.tsv')
        result=subprocess.run(['kmutate',file,'--root','.', '--run',cmd,'--max','1','--seed','1254','--out',path],cwd=src,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        print(file,result.returncode,result.stdout[-700:],flush=True)
        if not path.exists():raise RuntimeError(file)
if __name__=='__main__':
    mutations(Path(sys.argv[1]).resolve(),sys.argv[2:])
