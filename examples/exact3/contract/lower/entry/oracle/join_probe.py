"""Reproduce the candidate aggregate import fix without changing any input file."""
from pathlib import Path
import hashlib, json, os, re, runpy, shutil, subprocess, sys, tempfile

here=Path(__file__).resolve().parent
sys.path.insert(0,str(here.parents[1]/'oracle'))
from groups import assemble, import_records, joined, src
from tool_identity import identity, require_unchanged

initial=identity()
work=Path(tempfile.mkdtemp(prefix='entry-join.',dir=os.environ['CARGO_TARGET_DIR'])).resolve()
print(work,flush=True)
source,paths=assemble()
changed={}
for name in paths:
    if name not in ('params/vendor/kernel_flat.lsrk','params/kernel.lsrk'): continue
    body=joined(src/name).expandtabs(2)
    qualified,n=re.subn(r'\bks_scale_(column|evaluate)\(',r'cl_params_ks_scale_\1(',body)
    assert source.count(body)==1 and n
    changed[name]=n
    source=source.replace(body,qualified)
assert sum(changed.values())==6,changed
parent=runpy.run_path(str(src/'collections/oracle/linked.py'))['parent']
source=import_records(parent(source,work))
shutil.copyfile(src/'types.lsrk',work/'types.lsrk')
(work/'combined.lsrk').write_text(source)
hashes={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(work.glob('*.lsrk'))}
result=subprocess.run([os.environ['LASER'],'verify','combined.lsrk','--lean'],cwd=work,
                      env=dict(os.environ,TMPDIR=str(work)),text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
(work/'verify.log').write_text(result.stdout)
if result.returncode:
    print(result.stdout[-2000:])
    sys.exit(result.returncode)
approved,total=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',result.stdout).groups())
require_unchanged(initial,'entry scratch join')
report=dict(**initial,command='laser verify combined.lsrk --lean',files=len(paths),qualified=changed,
            helper='collections/oracle/linked.py parent',sha256=hashes,approved=approved,residual=total-approved)
(here/'join_probe.json').write_text(json.dumps(report,indent=2)+'\n')
print(report)
