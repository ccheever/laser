import subprocess as sp, os, tempfile, sys
from pathlib import Path
from join import source

name=sys.argv[1]
from clock import tests
program=source([name])+'\n'+(tests() if name=='deadline' else Path('oracle',name+'.lsrk').read_text())
if name=="messages":
    from harvest import render
    program+=render()
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as d:
    path=Path(d)/'probe.lsrk'
    path.write_text(program)
    dest=path.with_suffix('.wasm')
    sp.run([os.environ['LASER'],'build',path,'--lean','--dev','--target=wasm32','-o',dest],check=True,stdout=sp.DEVNULL)
    sp.run(['node','oracle/wasm.js',dest,str(program.count('fn test_'))],check=True)
