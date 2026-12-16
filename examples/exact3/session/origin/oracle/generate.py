import shutil, subprocess, os, json
from pathlib import Path

def generate(work, count=1_000_000):
    cmd=['cargo','build','--offline','--locked','--message-format=json','-p','exact-session-host']
    data=subprocess.check_output(cmd,cwd=work/'tree',text=True)
    paths=[Path(f) for line in data.splitlines() for f in json.loads(line).get('filenames',[])]
    for file in ['generate.rs','observe.rs','observed_guard.rs']:
        shutil.copy(Path('oracle')/file,work)
    shutil.copy('oracle/adapter/host.rs',work)
    args=['rustc','--edition=2021','-O','-Awarnings','generate.rs','-L.','-lstatic=origin']
    for name in ('serde_json','exact_session_host'):
        lib=next(p for p in paths if p.suffix=='.rlib' and (p.stem=='lib'+name or p.name.startswith('lib'+name+'-')))
        args.extend(['--extern',name+'='+str(lib)])
    subprocess.run(args+['-Ldependency='+str(p.parent) for p in paths],cwd=work,check=True)
    output=subprocess.check_output(['./generate',str(count)],cwd=work,text=True)
    n,errors,ids,seen,writers,taken=map(int,output.split())
    assert n==count and errors>0 and ids>0 and seen==2*count and 0<writers<seen and 0<taken<n
    return dict(command=' '.join(cmd),driver=f'rustc -O generate.rs && ./generate {count}',
                paths=n,root_comparisons=n,documents=n,errors=errors,ids=ids,host_values=seen,host_writers=writers,
                observer_starts=n,observer_doors=taken)
