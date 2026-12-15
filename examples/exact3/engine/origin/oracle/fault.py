"""Exercise the affected implementation with committed vectors inside kmutate's copy."""
import os,sys,tempfile,subprocess
from pathlib import Path
import replay
module=sys.argv[1]
files=['types','lib']
if module=='catalog': files=['vendor/store/collection-api/lib','vendor/store/collection-api/digest']+files
if module!='lib':files.append(module)
if module=='lib':files.append('links')
src='\n'.join(Path(f+'.lsrk').read_text() for f in files)
tags={'lib':{'sets','turn'},'links':{'links'},'paged':{'next'},'catalog':{'catalog'}}
tests=replay.generate(Path('oracle/observed.txt').read_text(),tags[module])
if module in ('lib','links'):
    from vectors import cases
    tests+=cases(Path('oracle/vectors.txt').read_text())
with tempfile.TemporaryDirectory() as d:
    f=Path(d)/'mutation.lsrk'
    f.write_text(src+tests)
    sys.exit(subprocess.call([os.environ['LASER'],'test',str(f)],env=dict(os.environ,CCC_OVERRIDE_OPTIONS='x-fuse-ld=lld')))
