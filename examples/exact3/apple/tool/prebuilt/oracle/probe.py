"""Look up proposed providers in the joined graph, then build the minimal caller alone."""
import os,re,subprocess
from pathlib import Path
d=Path(os.environ['TMPDIR'])/'joined'
body=(d/'apple_join.lsrk').read_text()
for p in sorted(Path('repro').glob('*.lsrk')):
    text=p.read_text()
    names=re.findall(r'\b(at_\w+)\(',text)
    for name in names:
        if re.search(r'^((pub )?fn|record) '+name+r'\b',body,re.M):
            raise ValueError('provider now present: '+name)
    (d/'probe.lsrk').write_text(text)
    r=subprocess.run([os.environ['LASER'],'build','probe.lsrk','--release','--lean','--static-lib','probe.a'],cwd=d,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    print(p,r.returncode,r.stdout[:330],flush=True)
    assert (r.returncode!=0 and all(x in r.stdout for x in names)) if names else r.returncode==0
