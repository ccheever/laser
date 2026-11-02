#!/usr/bin/env python3
"""Guard every Lake invocation inside the repository's input regeneration scripts.
Usage, after building validator-s4shape and validator-s4v2r (repo root):
  python3 showcase/checking/regenerate.py
Runs showcase/lexer/regenerate-route-b.sh, unchanged. A temporary PATH shim
under raw/cc0 forwards each Lake call through measure.py, preserving its cwd
and actual exit status. Generated proposal inputs stay at the paths consumed
by existing sources; profiling logs/data stay under raw/cc0.
"""
import os, shutil, subprocess, sys, time
from pathlib import Path

ROOT=Path(__file__).resolve().parents[2]

def main():
    if len(sys.argv)>1 and sys.argv[1]=='--lake':
        tag='regen-lake-'+str(time.time_ns())
        return subprocess.call([sys.executable,str(ROOT/'showcase/checking/measure.py'),tag,
                                str(Path.cwd()),'--',os.environ['CC0_LAKE_BINARY'],
                                '--no-cache',*sys.argv[2:]],env={**os.environ,'LAKE_JOBS':'1','LEAN_NUM_THREADS':'1'})
    lake=shutil.which('lake')
    if not lake: raise SystemExit('lake not found')
    shim_dir=ROOT/'raw/cc0/regen-bin'; shim_dir.mkdir(parents=True,exist_ok=True)
    shim=shim_dir/'lake'
    shim.write_text('#!/usr/bin/env python3\nimport runpy,sys\n'
                    'sys.argv=['+repr(str(Path(__file__).resolve()))+',"--lake",*sys.argv[1:]]\n'
                    'runpy.run_path(sys.argv[0],run_name="__main__")\n')
    shim.chmod(0o755)
    env={**os.environ,'CC0_LAKE_BINARY':lake,'PATH':str(shim_dir)+os.pathsep+os.environ['PATH'],
         'LAKE_JOBS':'1','LEAN_NUM_THREADS':'1','CARGO_NET_OFFLINE':'true','PYTHONDONTWRITEBYTECODE':'1'}
    return subprocess.call([sys.executable,str(ROOT/'showcase/checking/measure.py'),
                            'regenerate-route-b','.', '--','sh',
                            str(ROOT/'showcase/lexer/regenerate-route-b.sh')],cwd=ROOT,env=env)

if __name__=='__main__': sys.exit(main())
