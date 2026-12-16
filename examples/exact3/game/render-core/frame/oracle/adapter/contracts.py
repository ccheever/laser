"""Expose the lead's contract graph until it is in shared/sources.order."""
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile


def build(src):
    provider = Path(__file__).resolve().parents[3]/'shared/contracts'
    work = Path(tempfile.mkdtemp(prefix='contract.',dir=src.parents[3]))
    target = Path(os.environ['CARGO_TARGET_DIR'])/'rc-ffi'
    target.mkdir(exist_ok=True, parents=True)
    shutil.copyfile(provider/'types.lsrk',work/'types.lsrk')
    # Resolve imports in the scratch join, just as in the main graph.
    parts = ['from "types.lsrk" import RcWriter, RcPlan, RcCheckedBatch\n']
    for name in ('writer','passes'):
        unit = (provider/(name+'.lsrk')).read_text()
        parts.append(re.sub(r'^from .*', '', unit, flags=re.M))
    (work/'borrowed.lsrk').write_text('\n'.join(parts))
    def run(*cmd):
        p = subprocess.run(cmd,cwd=work,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (work/(Path(cmd[0]).name+'.log')).write_text(p.stdout)
        if p.returncode:
            raise RuntimeError(p.stdout[-1800:])
    run(os.environ['LASER'],'build','borrowed.lsrk','--release','--lean',
        '--emit-abi','abi','--static-lib','libborrowed.a')
    digest = hashlib.sha256((work/'libborrowed.a').read_bytes()).hexdigest()
    native = 'rc_contract_'+digest[:16]
    run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name',native,
        'abi/borrowed.rs','-Lnative='+str(work),'-lstatic=borrowed','-o',str(target/f'lib{native}.rlib'))
    with (src/'lib.rs').open('a') as f:
        f.write(f'\nextern crate {native} as frame_contract;\n')
