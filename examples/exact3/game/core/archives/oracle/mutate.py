"""Require a named value failure, never a build failure."""
from focus import focus
import os, subprocess
from pathlib import Path
src=Path('replay.lsrk').read_text()
faults=[('prefix.len>32','prefix.len>=32','prefixes'),('valid==0: return GC_AR_NO_ROOT','valid==0: return 0','prefixes')]
faults += [("!=gc_archives_hash(src.tail(16))","==gc_archives_hash(src.tail(16))","assembly"),("if len>4294967295-start","if len>=4294967295-start","runs")]
faults += [("version<3 or version>5","version<=3 or version>5","compact"),("if q[11]==0:","if q[11]!=0:","worker")]
for i,(old,new,case) in enumerate(faults):
    assert src.count(old)==1,old
    p=Path(f'fault{i}.lsrk')
    p.write_text(focus(src.replace(old,new),['test_gc_archives_'+case]))
    r=subprocess.run([os.environ['LASER'],'test',str(p)],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    Path(f'fault{i}.log').write_text(r.stdout)
    assert r.returncode and 'test_gc_archives_'+case in r.stdout, r.stdout
    print(old,'=>',new,'refused')
