"""Run a bounded sweep on each unit, reusing the immutable oracle vectors."""
from pathlib import Path
import hashlib, os, runpy, subprocess, sys
here=Path(__file__).resolve().parent
runner=runpy.run_path(str(here/'run.py'))
from focus import focus

def replay(unit):
    if unit in ("names","placement","keywords","tracks","limits"):
        tests=runner["tests"]().split("// Raw grid cases")[0].rstrip()
        body=runner["code"]().split("// cssparser accumulates")[0]
        # Only retained functions from the original five files are needed.
        marker="\n// grid legacy sweep\n"
        body=focus(body+marker,marker,tests)
    else:
        body=runner["code"]()
        tests=runner["tests"]().split("// Raw grid cases")[1]
        marker="\n// grid sweep\n"
        body=focus(body+marker,marker,tests)
    return body+'\n'+tests

def digest(unit):
    h=hashlib.sha256(replay(unit).encode())
    for p in (here/"run.py",here/"sweep.py",here.parents[1]/"oracle/focus.py"):
        h.update(p.read_bytes())
    h.update(os.environ['K_PIN'].encode())
    return h.hexdigest()

if __name__=="__main__":
    unit=sys.argv[1]
    if os.getenv("KMUTATE_ROOT"):
        path=Path(os.environ["KMUTATE_ROOT"])/"grid_replay.lsrk"
        path.write_text(replay(unit))
        os.execv(os.environ['LASER'],[os.environ['LASER'],'test',str(path),'--native-timeout-ms','8000','--json'])
    path=here/'sweeps'/(unit+'.tsv')
    path.parent.mkdir(exist_ok=True)
    cmd=['kmutate','grid/'+unit+'.lsrk','--root','.','--jobs','2','--max','40','--timeout','40','--out',str(path),
         '--run','python3 -B grid/oracle/sweep.py '+unit]
    value=digest(unit)
    proc=subprocess.run(cmd)
    assert value==digest(unit)
    assert proc.returncode in (0,1) and path.exists()
    path.with_suffix('.sha256').write_text(value+'\n')
