"""Fast Wasm replay for kmutate. The main gate additionally runs all native arms."""
import os,subprocess,tempfile,sys
from pathlib import Path
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as folder:
    tmp=Path(folder)
    module=tmp/'fault.lsrk'
    subprocess.run([sys.executable,'oracle/replay.py',module,'oracle/vectors.tsv'],check=True)
    subprocess.run([os.environ['LASER'],'build',module,'--release','--lean','--target=wasm32','--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576','-o',tmp/'fault.wasm'],check=True,stdout=subprocess.DEVNULL)
    subprocess.run(['node','oracle/run.js',tmp/'fault.wasm',str(module.read_text().count('pub fn test_ast_'))],check=True,timeout=15)
