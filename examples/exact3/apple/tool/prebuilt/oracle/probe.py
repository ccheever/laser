"""Run missing-provider repros against the actual joined symbols."""
import os,re,subprocess
from pathlib import Path
d=Path(os.environ['TMPDIR'])/'joined'
head,body=(d/'apple_join.lsrk').read_text().split('\n',1)
for p in sorted(Path('repro').glob('*.lsrk')):
    text=p.read_text()
    imports=re.findall('^from .* import (.*)',text,re.M)
    extra=[name for name in imports if name not in head.split(' import ')[1].split(', ')]
    module=head+''.join(', '+name for name in extra)+'\n'+body+'\n'+re.sub('^from .*','',text,flags=re.M)
    (d/'probe.lsrk').write_text(module)
    r=subprocess.run([os.environ['LASER'],'verify','probe.lsrk','--lean'],cwd=d,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    print(p,r.returncode,r.stdout[:230],flush=True)
