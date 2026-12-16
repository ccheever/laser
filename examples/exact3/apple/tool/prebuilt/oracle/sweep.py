"""A bounded kmutate sample. Replays invoke only the compiled K and committed vectors."""
import os, re, subprocess, sys
from pathlib import Path
import check

def probe():
    src=check.join()+check.probes()
    w=Path.cwd()/'trial'
    w.mkdir(exist_ok=True)
    (w/'types.lsrk').write_bytes((check.w/'types.lsrk').read_bytes())
    (w/'check.lsrk').write_text(src)
    return subprocess.call([check.laser,'test','check.lsrk','--pilot-fuel','200000000'],env=check.kenv,cwd=w)

def survey(files):
    results={}
    for name in files:
        dest=check.w/(name+'.tsv')
        dest.unlink(missing_ok=True)
        command=['kmutate',name,'--root','.','--max','2','--seed','17','--out',str(dest),'--run',
            'TMPDIR="$PWD" python3 -B oracle/sweep.py probe']
        result=subprocess.run(command,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,
            env=dict(os.environ,PREBUILT_LEAD=str(Path('..').resolve())))
        print(name,result.returncode,result.stdout[-600:],flush=True)
        if not dest.exists():
            raise RuntimeError(result.stdout)
        results[name]=dest.read_text()
    return results

if __name__=='__main__':
    if sys.argv[1:]==['probe']: sys.exit(probe())
    survey(sys.argv[1:] or [x for x in Path('order').read_text().splitlines() if x!='wire.lsrk'])
