from pathlib import Path
import os, shutil, subprocess, tempfile

def guard():
    root=Path(__file__).resolve().parent
    dest=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'sources-shared'
    dest.mkdir(parents=True,exist_ok=True)
    with tempfile.TemporaryDirectory(dir=dest) as temp:
        for file in ('ground.lsrk','saved.lsrk','check_saved.lsrk'):
            shutil.copyfile(root/file,Path(temp)/file)
        subprocess.run([os.environ['LASER'],'build','check_saved.lsrk','--release','--lean',
            '--target=wasm32','-o','guard.wasm'],cwd=temp,check=True,stdout=subprocess.DEVNULL)
        subprocess.run(['node',root/'guard.js'],cwd=temp,check=True)
if __name__=='__main__': guard()
