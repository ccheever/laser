import os,sys,shutil,subprocess
from pathlib import Path
import check,combined_check

def probe():
    trial=Path.cwd()/'trial'
    trial.mkdir(exist_ok=True)
    joined=trial/'joined'
    joined.mkdir(exist_ok=True)
    lead=Path(os.environ['PREBUILT_LEAD'])
    baseline=check.w/'joined/apple_join.lsrk'
    wire=(lead/'prebuilt/wire.lsrk').read_text().strip()
    body=baseline.read_text()
    assert body.count(wire)==1
    (joined/'apple_join.lsrk').write_text(body.replace(wire,Path("wire.lsrk").read_text().strip()))
    shutil.copy(lead/'types.lsrk',joined)
    check.run(check.laser,'build','apple_join.lsrk','--release','--lean','--static-lib','libat.a','--emit-abi','abi',cwd=joined)
    combined_check.run_vectors(trial)

def sweep():
    (check.w/'wire.lsrk.tsv').unlink(missing_ok=True)
    cmd=['kmutate','wire.lsrk','--root','.','--max','2','--seed','17','--out',str(check.w/'wire.lsrk.tsv'),
         '--run','python3 -B oracle/wire_sweep.py probe']
    subprocess.run(cmd,env=dict(os.environ,PREBUILT_LEAD=str(Path('..').resolve())),check=True)

if __name__=='__main__':
    if sys.argv[1:]==['probe']: probe()
    else: sweep()
