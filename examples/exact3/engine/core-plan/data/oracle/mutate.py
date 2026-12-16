"""Re-run a reproducible sample for each implementation file."""
import os
from pathlib import Path
import subprocess
import sys

def sweep(count):
    env=dict(os.environ,CP_DATA_SHARED=str(Path('../shared').resolve()))
    cmd='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/smoke.py'
    for file in Path('join.txt').read_text().splitlines():
        dest=Path('oracle/mutations')/(Path(file).stem+'.tsv')
        dest.parent.mkdir(exist_ok=True)
        args=['kmutate',file,'--root','.','--run',cmd,'--seed','1','--max',str(count),'--out',str(dest)]
        print(*args,flush=True)
        run=subprocess.run(args,env=env)
        if run.returncode not in (0,1) or not dest.exists():
            raise RuntimeError(file)

if __name__=='__main__':
    sweep(int(sys.argv[1]))
