"""Re-run a reproducible sample for each implementation file."""
import os
from pathlib import Path
import subprocess
import sys

def sweep(count, files=None):
    env=dict(os.environ,CP_DATA_SHARED=str(Path('../shared').resolve()))
    cmd='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/smoke.py'
    dirty=[]
    for file in files or Path('join.txt').read_text().splitlines():
        test=cmd if file!='owner.lsrk' else cmd.replace('smoke.py','native.py')
        dest=Path('oracle/mutations')/(Path(file).stem+'.tsv')
        dest.parent.mkdir(exist_ok=True)
        args=['kmutate',file,'--root','.','--run',test,'--seed','1','--max',str(count),'--out',str(dest)]
        print(*args,flush=True)
        run=subprocess.run(args,env=env)
        if run.returncode not in (0,1) or not dest.exists():
            raise RuntimeError(file)
        if run.returncode or 'SURVIVED' in dest.read_text():
            dirty.append(file)
    if dirty: raise SystemExit("Inspect mutation reports for "+", ".join(dirty))

if __name__=='__main__':
    sweep(int(sys.argv[1]),sys.argv[2:])
