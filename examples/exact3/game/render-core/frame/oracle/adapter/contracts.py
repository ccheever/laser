"""Stage the lead's modules unchanged and link the frame consumers."""
import hashlib
import os
from pathlib import Path
import subprocess
import sys
import tempfile

def build(src):
    here=Path(__file__).resolve().parents[2]/'contracts'
    sys.path.insert(0,str(here))
    from runner import stage
    work=Path(tempfile.mkdtemp(prefix='contract.',dir=src.parents[3]))
    target=Path(os.environ['CARGO_TARGET_DIR'])/'rc-ffi'
    target.mkdir(exist_ok=True,parents=True)
    stage(work,'state')
    (work/'state.lsrk').rename(work/'borrowed.lsrk')
    def run(*cmd):
        p=subprocess.run(cmd,cwd=work,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (work/(Path(cmd[0]).name+'.log')).write_text(p.stdout)
        if p.returncode: raise RuntimeError(p.stdout[-1800:])
    run(os.environ['LASER'],'build','borrowed.lsrk','--release','--lean',
        '--emit-abi','abi','--static-lib','libborrowed.a')
    binding=work/'abi/borrowed.rs'
    if (work.parent/'witness.rs').exists():
        from runner import controls
        controls(work,binding,1000000)
        binding=work/"witness.rs"
    digest=hashlib.sha256((work/'libborrowed.a').read_bytes()+binding.read_bytes()).hexdigest()
    native='rc_contract_'+digest[:16]
    run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name',native,
        binding,'-Lnative='+str(work),'-lstatic=borrowed','-o',str(target/f'lib{native}.rlib'))
    with (src/'lib.rs').open('a') as f:
        f.write(f'\nextern crate {native} as frame_contract;\n')
