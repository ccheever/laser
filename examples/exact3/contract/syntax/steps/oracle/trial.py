"""Rebuild reachable production code under kmutate and replay the frozen ABI."""
import os,subprocess,sys
from pathlib import Path
w=Path(os.environ['STEPS_WORK'])
files=Path('sources.txt').read_text().split()
s=(w/'prefix.lsrk').read_text()+''.join(Path(f).read_text() for f in files)
Path('source.lsrk').write_text(s)
with open('trial.lsrk','w') as stream:
    subprocess.run([sys.executable,'oracle/focus.py','source.lsrk','--abi'],stdout=stream,check=True)
cmd=[os.environ['LASER'],'build','trial.lsrk','--release','--lean','--target=wasm32','--wasm-export','laser_cs_steps_parse','--wasm-export','laser_cs_is_launch','--wasm-export','laser_cs_same_launch']
file=os.environ['STEPS_FILE']
mode='baseline' if Path(file).read_bytes()==(w/file).read_bytes() else 'changed'
with (w/(file+'.'+mode+'.log')).open('wb') as log:
    status=subprocess.run(cmd,stdout=log,stderr=log).returncode
    if not status:
        status=subprocess.run(['node',str(Path('oracle/wasm.js').resolve()),str(Path('trial.wasm').resolve())],cwd=w,stdout=log,stderr=log).returncode
sys.exit(status)
