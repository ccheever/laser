import tempfile,os,shutil,hashlib
from pathlib import Path
import replay

def bridge():
    root=Path(__file__).resolve().parent
    dest=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'sources-shared'
    dest.mkdir(parents=True,exist_ok=True)
    with tempfile.TemporaryDirectory(dir=dest) as tmp:
        d=Path(tmp)
        files=list(root.glob('*.lsrk'))
        files.extend(root.parents[1]/'3d/shared'/f for f in ['changed_paths.lsrk','proxy.lsrk','patch.lsrk'])
        for p in files+[root/'suite.js']: shutil.copyfile(p,d/p.name)
        replay.base=d
        try:
            return dict(tests=replay.run('bridge'),inputs={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in files if not p.name.startswith('check_') or p.name=='check_bridge.lsrk'})
        finally:
            replay.base=root
if __name__=='__main__': print(bridge())
