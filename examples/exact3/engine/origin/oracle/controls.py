"""Exercise the three Core-only examples separately. They never invoke origin K."""
from pathlib import Path
import os, json, subprocess
tree=Path(os.environ['RUST_TREE'])
work=Path(os.environ['TMPDIR'])/'controls'
work.mkdir(exist_ok=True,parents=True)
drivers=['hello-session-host','hello-session-reply-seed','notebook-memory-styled-host']
cmd=['cargo','build','--offline','--locked','--all-features','-p','exact-engine-origin','--message-format=json']
for d in drivers:cmd.extend(['--example',d])
data=subprocess.check_output(cmd,cwd=tree,text=True)
artifacts=[json.loads(line) for line in data.splitlines() if line.startswith('{')]
artifacts=[r for r in artifacts if r['reason']=='compiler-artifact']
dirs={str(Path(f).parent) for r in artifacts for f in r['filenames']}
contract=next(f for r in artifacts if r['target']['name']=='contract' for f in r['filenames'] if f.endswith('.rlib'))
binaries={r['target']['name']:r['executable'] for r in artifacts if r['executable']}
subprocess.run(['rustc','--edition=2021',Path('oracle/controls.rs').resolve(),
                '-o','controls','--extern','contract='+contract,*['-Ldependency='+d for d in sorted(dirs)]],cwd=work,check=True)
subprocess.run([work/'controls',tree/'apps/hello/app.contract',Path('oracle/memory.contract').resolve()],cwd=work,check=True)
(work/'reply').write_bytes(b' '*200)
for i,name in enumerate(drivers):
    out=subprocess.check_output([binaries[name],work/('plan-1' if i==2 else 'plan-0'),work/'reply'],cwd=work,text=True)
    if i==2: assert 'Ok(Texts(["a"]))' in out
    print(name,out.strip())
