"""Exercise the public owner fields in pending, live and retired slots."""
import os
from pathlib import Path
import subprocess
import tempfile


def check(work,run,unit='holds',lib='holds'):
    path=work/'loans'/(unit+'.rs')
    run('env','STORE_OWNER='+str(path),'rustc','--edition=2021','holds/oracle/adapter/slots.rs',
        '-L',work,'-l','static='+lib,'-o',work/'slots')
    run(work/'slots')


if __name__=='__main__':
    def run(*args):
        subprocess.run(args,check=True)
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
        work=Path(tmp)
        src=work/'holds.lsrk'
        src.write_text('\n'.join(Path(p).read_text() for p in ('types.lsrk','holds/stack.lsrk','holds/owner.lsrk')))
        run(os.environ['LASER'],'build',src,'--owner','GsHolds','--release','--lean',
            '--emit-abi',work/'loans','--static-lib',work/'libholds.a')
        check(work,run)
        run('env','STORE_OWNER='+str(work/'loans/holds.rs'),'rustc','--edition=2021',
            'oracle/holds/session.rs','-L',work,'-l','static=holds','-o',work/'original')
        run(work/'original')
