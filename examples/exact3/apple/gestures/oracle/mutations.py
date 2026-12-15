"""Seed K faults in isolated copies using the committed Rust answers."""
import os,sys,subprocess,shutil
from pathlib import Path
root=Path.cwd()
d=Path(os.environ["TMPDIR"])
names=('bridge','queues','snapshot','reorder','payload','store')
limit=12
def audit(files=names):
    audit=d/'faults'
    audit.mkdir(exist_ok=True)
    (audit/'vendor/motion/vendor/num').mkdir(exist_ok=True,parents=True)
    (audit/'oracle').mkdir(exist_ok=True)
    for f in ['join',*Path('join').read_text().splitlines(),'oracle/fault.py','oracle/wasm.py','oracle/wasm.mjs','oracle/test.py','oracle/replay.py','oracle/vectors.txt','oracle/queue.lsrk','oracle/boundary.lsrk']:
        shutil.copyfile(f,audit/f)
    for name in files:
        cmd=['kmutate',name+'.lsrk','--root','.', '--max',str(limit),'--seed','19','--jobs',os.environ.get('GESTURE_MUTATION_JOBS','3'),'--timeout','3600','--out',str(d/(name+'.tsv')),'--run','python3 -B oracle/fault.py']
        print(cmd,flush=True)
        (d/(name+'.tsv')).unlink(missing_ok=True)
        result=subprocess.run(cmd,cwd=audit,env=dict(os.environ,GESTURE_OUT=str(d)))
        if not (d/(name+'.tsv')).exists(): raise RuntimeError(result)
if __name__=='__main__': audit(sys.argv[1:] or names)
