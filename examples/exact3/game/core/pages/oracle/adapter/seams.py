"""Execute the shared owners' actual test bodies with the Pages providers."""
from pathlib import Path
import re,sys,os,subprocess
sys.path.insert(0,str(Path(__file__).resolve().parent.parent))
from parity import test
from shared import core
parts=[]
for name in ('pagehash','blockbind','tickets','ordkeys'):
    src=(core/'shared'/(name+'_test.lsrk')).read_text()
    parts.append(re.sub(r'^from .*\n','',src,flags=re.M))
unit=Path('seams.lsrk')
unit.write_text(Path('wasm32/pages.lsrk').read_text()+''.join(parts))
report=test(unit)
assert report['passed']>=10
subprocess.run([os.environ['LASER'],'build',unit,'--target=wasm32','--release','--lean','-o','seams.wasm'],check=True)
subprocess.run(['node',Path(__file__).with_name('seams.mjs')],check=True)
