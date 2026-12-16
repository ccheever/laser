"""Stage the lead's modules unchanged and link the frame consumers."""
import hashlib
import re
import os
from pathlib import Path
import subprocess
import sys
import tempfile

def share_storage(work):
    # The imported graph includes the same storage objects as the join.
    # A cdylib can pull both archives in full. Resolve the storage calls
    # once from the production join, including in the native probe.
    joined=work.parent/'libjoined.a'
    if not joined.exists(): return []
    def symbols(archive):
        out=subprocess.check_output(['nm','-A','-g','--defined-only',archive],cwd=work,text=True)
        for line in out.splitlines():
            label,kind,name=line.split()
            yield label.rsplit(':',2)[1],name
    provided={name for _,name in symbols('../libjoined.a')}
    objects={}
    for member,name in symbols('libborrowed.a'):
        objects.setdefault(member,set()).add(name)
    removed=[]
    for member,names in objects.items():
        if not names & provided: continue
        assert names<=provided and all(n.startswith(('laser_rc_dirty_', 'laser_rc_mirror_')) for n in names)
        removed.append(member)
    if removed:
        subprocess.run(['ar','d','libborrowed.a',*removed],cwd=work,check=True)
    assert not any(n in provided for _,n in symbols('libborrowed.a'))
    return ['-Lnative=..','-lstatic=joined']


def build(src):
    here=Path(__file__).resolve().parents[2]/'contracts'
    sys.path.insert(0,str(here))
    from runner import stage
    work=Path(tempfile.mkdtemp(prefix='contract.',dir=src.parents[3]))
    target=Path(os.environ['CARGO_TARGET_DIR'])/'rc-ffi'
    target.mkdir(exist_ok=True,parents=True)
    imports={}
    bodies=[]
    for unit in sorted(here.glob('*.lsrk')):
        if unit.stem.endswith('_test'): continue
        stage(work,unit.stem)
        for line in unit.read_text().splitlines():
            found=re.fullmatch(r'from "([^"]+)" import (.*)',line)
            if found:
                imports.setdefault(found[1],set()).update(m.strip() for m in found[2].split(','))
            else: bodies.append(line)
    header=[f'from "{file}" import '+', '.join(sorted(names)) for file,names in imports.items()]
    (work/'borrowed.lsrk').write_text('\n'.join(header+bodies)+'\n')
    def run(*cmd):
        p=subprocess.run(cmd,cwd=work,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        (work/(Path(cmd[0]).name+'.log')).write_text(p.stdout)
        if p.returncode: raise RuntimeError(p.stdout[-1800:])
    run(os.environ['LASER'],'build','borrowed.lsrk','--release','--lean',
        '--emit-abi','abi','--static-lib','libborrowed.a')
    libraries=share_storage(work)
    binding=work/'abi/borrowed.rs'
    if (work.parent/'witness.rs').exists():
        from runner import controls
        controls(work,binding,1000000,libraries)
        binding=work/"witness.rs"
    digest=hashlib.sha256((work/'libborrowed.a').read_bytes()+binding.read_bytes()).hexdigest()
    native='rc_contract_'+digest[:16]
    run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name',native,
        binding,'-Lnative='+str(work),'-lstatic=borrowed','-o',str(target/f'lib{native}.rlib'))
    with (src/'lib.rs').open('a') as f:
        f.write(f'\nextern crate {native} as frame_contract;\n')
