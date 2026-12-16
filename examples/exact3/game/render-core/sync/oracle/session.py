"""Build the persistent owner separately, as required by the native owner ABI."""
from pathlib import Path
import hashlib
import os
import re
import subprocess
import sys
import tempfile

group = Path(__file__).resolve().parents[1]
root = group.parent
laser = os.environ['LASER']


def source(owner):
    files = [root/'types.lsrk']
    files.extend(root/'vendor/game/core/shared'/name for name in ['payload.lsrk','instance.lsrk'])
    files.append(group/'vendor/game/core/shared/owner.lsrk')
    files.extend(root/'shared/contracts'/name for name in ['seats.lsrk','passes.lsrk','instance_rows.lsrk'])
    for name in (group/'native/sources.order').read_text().split():
        if owner or name!='owner.lsrk':
            files.append(group/'native'/name)
    body='\n'.join(path.read_text() for path in files)
    return re.sub('^pub fn ', 'fn ',re.sub('^from .*','',body,flags=re.M),flags=re.M)


def build(work):
    body=source(True)
    (work/'rcsync.lsrk').write_text(body)
    subprocess.run([laser,'build','rcsync.lsrk','--release','--lean','--owner','RcSyncSession',
                    '--emit-abi','bindings','--static-lib','librcsync.a'],cwd=work,check=True)
    return hashlib.sha256(body.encode()).hexdigest()


def install(src):
    target=Path(os.environ['CARGO_TARGET_DIR'])
    work=Path(tempfile.mkdtemp(dir=target,prefix='session.'))
    digest=build(work)
    name='rc_sync_'+digest[:16]
    deps=target/'rc-ffi'
    deps.mkdir(exist_ok=True)
    subprocess.run(['rustc','--edition=2021','-O','--crate-name',name,'--crate-type=rlib',
                    'bindings/rcsync.rs','-Lnative=.','-lstatic=rcsync','-o',deps/f'lib{name}.rlib'],
                   cwd=work,check=True)
    with (src/'renderer.rs').open('a') as handle:
        handle.write(f'\nextern crate {name} as sync_host;\n')


if __name__=='__main__':
    build(Path(sys.argv[1]))
