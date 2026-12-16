from pathlib import Path as P
import os, json, shutil

def compare(work,run):
    args=['cargo','build','--offline','--locked','-p','exact-plan','--message-format=json']
    data=run(*args,cwd=os.environ['RUST_TREE'],env=dict(os.environ,CARGO_PROFILE_DEV_DEBUG='0'))
    files=[P(f) for row in data.splitlines() for f in json.loads(row).get('filenames',[]) if f.endswith('.rlib')]
    plan,=[f for f in files if f.name.startswith('libexact_plan-')]
    shutil.copy('oracle/walk.rs',work)
    run('rustc','--edition=2021','-O',work/'walk.rs','--extern','exact_plan='+str(plan),
        *['-Ldependency='+str(d) for d in sorted({f.parent for f in files})],
        '-L',work,'-lstatic=resources','-o',work/'walk')
    return json.loads(run(work/'walk'))
