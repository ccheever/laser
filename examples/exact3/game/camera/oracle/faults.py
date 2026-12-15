import os,subprocess
from pathlib import Path
w=Path(os.environ['TMPDIR'])
src=(w/'tests.lsrk').read_text()
faults=[
    ('inset','s.width-i.left-i.right','s.width-i.left+i.right'),
    ('lead','s.lead_hl, snap:', 's.half_life, snap:'),
    ('sweep','s.goal=s.requested*fraction','s.goal=s.requested'),
    ('fit','let pad: f32=0.0001','let pad: f32=0.001'),
]
for name,old,new in faults:
    assert src.count(old)==1,old
    path=w/(name+'.lsrk')
    path.write_text(src.replace(old,new))
    result=subprocess.run([os.environ['LASER'],'test',path],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (w/(name+'.log')).write_text(result.stdout)
    assert result.returncode and 'FAIL test_cam_' in result.stdout, (name,result.stdout[:500])
    print('refused', name)
(w/'mutations').write_text(str(len(faults)))
