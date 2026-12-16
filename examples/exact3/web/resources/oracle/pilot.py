"""Build the test-only Pilot runner against the checkout's compiler crates."""
from pathlib import Path as P
import json, os, subprocess

def build(work, run):
    repo=P.cwd().parents[3]
    target=P(os.environ['CARGO_TARGET_DIR'])/'resource-pilot'
    data=run('cargo','build','--offline','--locked','--release','-p','laser-ir','-p','laser-pilot',
             '--target-dir',target,'--message-format=json',cwd=repo,env=dict(os.environ,CARGO_PROFILE_RELEASE_LTO='false'))
    files=[P(f) for row in data.splitlines() for f in json.loads(row).get('filenames',[]) if f.endswith('.rlib')]
    args=[]
    for lib in ['laser_ir','laser_pilot']:
        path,=[f for f in files if f.name in ['lib'+lib+'.rlib'] or f.name.startswith('lib'+lib+'-')]
        args+=['--extern',lib+'='+str(path)]
    run('rustc','--edition=2021','-O','oracle/pilot.rs',*args,*['-Ldependency='+str(d) for d in sorted({p.parent for p in files})],'-o',work/'pilot')

if __name__=='__main__':
    build(P(os.environ['TMPDIR']),lambda *args,**kw:subprocess.check_output(args,text=True,**kw))
