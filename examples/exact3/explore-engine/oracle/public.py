"""Run the same public harvester against the adapter and compare every byte."""
from pathlib import Path
import hashlib, json, os, subprocess as sp

def replay(work):
    root=Path.cwd()
    tree=work/'workspace'
    cmd=['cargo','test','--no-run','--profile','host-dev','--locked','--offline',
         '-p','exact-explore-engine','--message-format=json']
    messages=sp.check_output(cmd,cwd=tree,text=True)
    artifacts=[v for v in map(json.loads,messages.splitlines()) if v['reason']=='compiler-artifact']
    libraries={v['target']['name']:path for v in artifacts for path in v['filenames'] if path.endswith('.rlib')}
    dirs=sorted({Path(path).parent for v in artifacts for path in v['filenames']
                 if path.endswith(('.rlib','.rmeta','.so','.dylib'))})
    (work/'control-libs.json').write_text(json.dumps(libraries))
    args=work/'public.args'
    args.write_text(''.join('-Ldependency='+str(d)+'\n' for d in dirs))
    exe=work/'public'
    build=['rustc','--edition=2024',root/'oracle/main.rs','@'+str(args),'-L',work,'-o',exe]
    for dep in ('exact_explore_engine','exact_model','exact_explore'):
        build.extend(['--extern',dep+'='+libraries[dep]])
    sp.run(build,cwd=tree,check=True)
    with (work/'public.log').open('wb') as log:
        result=sp.check_output([exe],cwd=tree,stderr=log)
    (work/'public.txt').write_bytes(Path('oracle/replay.lsrk').read_bytes()+b'\n'+result)

def audit(work):
    data=(work/'public.txt').read_bytes()
    assert data==Path('oracle/vectors.txt').read_bytes(),'adapter differs from public Rust vectors'
    return dict(cases=data.count(b'pub fn test_'),sha256=hashlib.sha256(data).hexdigest())
