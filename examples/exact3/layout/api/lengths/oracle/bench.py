"""One process per sample. wait4 reports bytes on Darwin and KiB on Linux."""
import os
import subprocess
import sys
from pathlib import Path


def sample(exe,mode):
    with subprocess.Popen([exe,mode],stdout=subprocess.PIPE) as p:
        data=p.stdout.read()
        _,status,usage=os.wait4(p.pid,0)
        p.returncode=os.waitstatus_to_exitcode(status)
        if p.returncode:
            raise subprocess.CalledProcessError(p.returncode,p.args)
    ns,answer=map(int,data.split())
    rss=usage.ru_maxrss
    return ns, (rss+1023)//1024 if sys.platform=='darwin' else rss, answer


def baseline(out,run,generator):
    lib=out/'liblengths_k.rlib'
    run('rustc','--edition=2024','--crate-name=lengths_k','--crate-type=rlib','-Copt-level=3',
        out/'lengths.rs',f'-Lnative={out}','-lstatic=lengths','-o',lib,cwd=Path(os.environ['RUST_TREE']))
    exe=generator('bench',link=['--extern',f'lengths_k={lib}'])
    print('sample,first,rust_ns,k_ns,rust_rss_kib,k_rss_kib,checksum')
    for i in range(9):
        order=['rust','k'] if i%2==0 else ['k','rust']
        results={mode:sample(exe,mode) for mode in order}
        r,k=results['rust'],results['k']
        assert r[2]==k[2]
        print(i,order[0],r[0],k[0],r[1],k[1],r[2],sep=',',flush=True)
