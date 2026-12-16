"""Compile the fail-fast Pilot runner from the pinned compiler checkout."""
from pathlib import Path
import os, subprocess, json

def build(target):
    here=Path(__file__).resolve().parent
    repo=here.parents[5]
    target.mkdir(exist_ok=True,parents=True)
    env=dict(os.environ,CARGO_TARGET_DIR=str(target),TMPDIR=str(target),CARGO_PROFILE_RELEASE_LTO='false')
    cmd=['cargo','build','--release','--offline','--locked','--message-format=json',
         '-p','laser-ir','-p','laser-pilot']
    result=subprocess.run(cmd,cwd=repo,env=env,text=True,stdout=subprocess.PIPE,check=True)
    paths={r['target']['name']:Path(f) for r in map(json.loads,result.stdout.splitlines())
           if r['reason']=='compiler-artifact' for f in r['filenames'] if f.endswith(('.rlib','.so','.dylib'))}
    binary=target/'pilot'
    args=['rustc','--edition=2024','-O',here/'pilot.rs','-o',binary]
    for name in ['laser_ir','laser_pilot']:
        args+=['--extern',name+'='+str(paths[name])]
    for d in sorted({p.parent for p in paths.values()}):
        args+=['-L','dependency='+str(d)]
    subprocess.run(args,env=env,cwd=target,check=True)
    return binary

if __name__=='__main__':
    print(build(Path(os.environ['CARGO_TARGET_DIR']).resolve()/'wc-pilot'))
