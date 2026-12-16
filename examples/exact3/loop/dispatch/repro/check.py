"""Stage in scratch and check the actual sibling boundaries without a Rust tree."""
import os,shutil,subprocess,tempfile
from pathlib import Path
root=Path(__file__).resolve().parent
loop=root.parents[1] if root.parent.name=='dispatch' else root.parent/'laser/examples/exact3/loop'
laser=os.environ['LASER']
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
    d=Path(d)
    for source in [loop/'types.lsrk',loop/'shared/unit_catalog.lsrk',root/'catalog.lsrk',root/'catalog.js']:
        shutil.copy(source,d)
    for path in sorted(root.glob('*_call.lsrk')):
        module=path.stem.split('_')[0]
        assert not (loop/module).exists(),f'{module} landed, retest the link'
        shutil.copy(path,d)
        proc=subprocess.run([laser,'check',path.name,'--json'],cwd=d,text=True,capture_output=True)
        message=(proc.stderr+proc.stdout).replace(str(d),'$TMPDIR').strip()
        print(path.name,proc.returncode,message[:280])
        assert proc.returncode and module+'.lsrk' in message
    subprocess.run([laser,'build','catalog.lsrk','--lean','--release','--target=wasm32','-o','catalog.wasm','--json'],cwd=d,stdout=subprocess.DEVNULL,check=True)
    subprocess.run(['node','catalog.js'],cwd=d,check=True)
