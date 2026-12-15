"""One process per sample. Report peak RSS, elapsed kernel ns and checksum."""
import os
from pathlib import Path

def baseline(out,run,generator):
    lib=out/'liblengths_k.rlib'
    run('rustc','--edition=2024','--crate-name=lengths_k','--crate-type=rlib','-Copt-level=3',
        out/'lengths.rs',f'-Lnative={out}','-lstatic=lengths','-o',lib,cwd=Path(os.environ['RUST_TREE']))
    exe=generator('bench',link=['--extern',f'lengths_k={lib}'])
    print('sample,first,rust_ns,k_ns,rust_rss_kib,k_rss_kib,checksum')
    for i in range(9):
        results={}
        order=['rust','k'] if i%2==0 else ['k','rust']
        for mode in order:
            timer=out/'peak'
            ns,answer=map(int,run('time','-f','%M','-o',timer,exe,mode).split())
            results[mode]=(ns,int(timer.read_text()),answer)
        r,k=results['rust'],results['k']
        assert r[2]==k[2]
        print(i,order[0],r[0],k[0],r[1],k[1],r[2],sep=',',flush=True)
