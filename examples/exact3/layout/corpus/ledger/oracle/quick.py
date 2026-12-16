"""Focused iteration only. Full evidence always comes from run.py and guard.py."""
import os,subprocess,sys
from pathlib import Path
assert len(sys.argv)==2
stem=sys.argv[1]
subprocess.run([sys.executable,'-B','ledger/oracle/sweep.py',stem,'all'],
               env={**os.environ,'KMUTATE_ROOT':str(Path('ledger').resolve())},check=True)
sys.argv[1:]=['definitions']
import toolchain,runpy
from group import OUT, native
from inputs import imports,production
path=OUT/'ledger.lsrk'
path.write_text(imports+production('ledger'))
print(native(path))
driver=runpy.run_path('ledger/oracle/run.py')
extra=driver['extra']
read=extra.__globals__['read']
def small(name):
    s=read(name)
    if name=='native':
        s=s.replace('0..1000000','0..1000').replace('grammar(1000000)','grammar(1000)').replace('0..19000','0..188')
    return s
extra.__globals__['read']=small
extra()
print('Development comparison passed on 188 seeds and 1000 generated iterations.')
