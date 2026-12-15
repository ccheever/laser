"""Inject in scratch only. A compilation failure is never a killed mutation."""
from pathlib import Path
import subprocess,os
s=Path(os.environ['S'])
cases=[
('0xcbf29ce484222325','0xcbf29ce484222324','wire'),
('if mode!=1: w[3]=end','if mode<=2: w[3]=end','wire'),
('magic=0x50524745','magic=0x50524744','replies'),
('gd_cases[p+1]==0','gd_cases[p+1]!=0','replies'),
('return 8\n','return 7\n','compressed'),
('life.bits=bits^flag','life.bits=bits^flag\n\t\tif event==7: life.bits=life.bits&0xfffffffb','overlapping'),
('life.generation+1','life.generation+0','overlapping'),
('wake.feedback=true','wake.feedback=false','wake'),
('wake.epoch+%1','wake.epoch+%0','wake'),
('if body==7: return 1','if body==7: return 3','outcomes'),
('if body==8: return presentation','if body==8: return 1','outcomes'),
('if body==7: return 1','if body==0: return 2\n\tif body==7: return 1','outcomes'),
]
for i,(before,after,test) in enumerate(cases):
    src=(s/'device.lsrk').read_text()
    assert before in src,before
    mut=s/'mut.lsrk'
    mut.write_text(src.replace(before,after,1))
    result=subprocess.run([os.environ['LASER'],'test',mut],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (s/f'mut{i}.log').write_text(result.stdout)
    assert result.returncode and 'FAIL test_gd_'+test in result.stdout, result.stdout[:1000]
    print('killed',i,test,flush=True)
