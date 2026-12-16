"""Repeat the fault injection on isolated copies. Keep raw reports in scratch."""
import os
from pathlib import Path
import subprocess
import sys

root=Path(os.environ['CARGO_TARGET_DIR'])/'server'/'mutations'
root.mkdir(exist_ok=True,parents=True)
os.environ['TMPDIR']=str(root)
failed=[]
for stem in sys.argv[1:] or sorted(p.stem for p in Path('.').glob('*.lsrk')):
    cmd='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; exec python3 -B oracle/mutate.py'
    args=['kmutate',stem+'.lsrk','--root','.','--jobs',os.getenv('SS_JOBS','1'),
          '--out',str(root/(stem+'.tsv')),'--run',cmd]
    with (root/(stem+'.log')).open('w') as log:
        proc=subprocess.run(args,stdout=log,stderr=subprocess.STDOUT)
    print((root/(stem+'.log')).read_text(),flush=True)
    if proc.returncode: failed.append(stem)
if failed: sys.exit('inspect '+', '.join(failed))
