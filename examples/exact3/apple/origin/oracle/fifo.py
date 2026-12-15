from pathlib import Path
import shutil

def source():
    return '\n'.join(Path(f+'.lsrk').read_text() for f in ('types','queue','oracle/queue'))

def owner(work,run):
    shutil.copyfile('oracle/owner.rs',work/'owner.rs')
    run(['rustc','--edition=2021','owner.rs','-Lnative=.','-lstatic=queue','-o','owner'],rung=2)
    return int(run([work/'owner'],rung=2))
