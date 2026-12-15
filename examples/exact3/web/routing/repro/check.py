"""Show which proposed provider imports still fail, outside production builds."""
import os,shutil,subprocess
from pathlib import Path
out=Path(os.environ['TMPDIR'])/'providers'
out.mkdir(exist_ok=True)
shutil.copy('../types.lsrk',out)
for f in Path('vendor/base/006').glob('*.lsrk'):
    shutil.copy(f,out)
for f in Path('../history/vendor').glob('*/*.lsrk'):
    shutil.copy(f,out)
for f in Path('../history/vendor/base/006').glob('*.lsrk'):
    assert f.read_bytes()==(Path('../../base/snapshot/006')/f.name).read_bytes()
    shutil.copy(f,out)
for name,group in [('routes','history'),('requests','mutation')]:
    src=Path('repro',name+'.lsrk')
    inputs=sorted(Path('..',group).glob('*.lsrk')) or [Path('..','types.lsrk')]
    # No functions are invented when a group has no production files.
    (out/'routingproviders.lsrk').write_text('\n'.join(f.read_text() for f in inputs)+'\n')
    shutil.copy(src,out)
    p=subprocess.run([os.environ['LASER'],'build',out/src.name,'--release','--lean','--emit-abi',out],text=True,capture_output=True)
    print(name,group,len(inputs),'exit',p.returncode)
    print((p.stdout+p.stderr).replace(str(out),'$TMPDIR/providers'))
