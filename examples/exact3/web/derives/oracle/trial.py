"""Bounded kmutate commands. Always compile the source in kmutate's copy."""
from pathlib import Path
import os
import shutil
import subprocess
import sys
import tempfile

def run(*args,**kwargs):
    subprocess.run(args,check=True,**kwargs)

def trial(name,fast):
    root=Path(os.environ['DERIVES_ROOT'])
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
        work=Path(tmp)
        shutil.copyfile(root/'../types.lsrk',work/'types.lsrk')
        base,=Path("vendor/base").glob("*/text.lsrk")
        shutil.copyfile(base,work/'text.lsrk')
        if fast:
            parts=['from "text.lsrk" import base_validate',Path(name+'.lsrk').read_text()]
            if name=='inputs':
                graph=Path('graph.lsrk').read_text()
                parts.extend([Path('runtime.lsrk').read_text(),graph.splitlines()[2],
                              graph[graph.index('fn web_derives_pop'):graph.index('fn web_derives_close')]])
        else:
            parts=[p.read_text() for p in sorted(Path('.').glob('*.lsrk'))]
        lines='\n'.join(parts).splitlines()
        source=work/'trial.lsrk'
        source.write_text('\n'.join(sorted(lines,key=lambda line:not line.startswith('from ')))+'\n')
        wasm=source.with_suffix('.wasm')
        run(os.environ['LASER'],'build',source,'--dev','--lean','--target=wasm32','-o',wasm)
        run('node','oracle/wasm.mjs',wasm,*([name] if fast else []))
        if not fast:
            import refusal
            def output(*args,**kwargs):
                return subprocess.check_output(args,text=True,**kwargs)
            assert refusal.exercise(work,output)>0

if __name__=='__main__':
    trial(sys.argv[1],sys.argv[2]=='fast')
