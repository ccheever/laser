"""Generate full stock comparison rounds for the published storage records."""
import shutil
from pathlib import Path


def compare_rows(c,env,count=1_000_000):
    path=c.work/'stock/kernel/style/examples/storage_rounds.rs'
    shutil.copy('storage/oracle/rounds.rs',path)
    project=path.with_name('resolve.inc')
    shutil.copy('storage/oracle/resolve.inc',project)
    try:
        log=c.cargo('stock','run','-p','exact-kernel-style','--example','storage_rounds','--',str(count),env=env)
        assert int(log)==count
        print('retained storage comparisons',count,flush=True)
        return dict(rounds=count,seed='5ca10031',ids=256,blocks=4)
    finally:
        path.unlink()
        project.unlink()


def compare_resolved(c,env):
    # The lead's stock probe compares pixel text, typed admission, the
    # final write decision and retained relative state to unmodified Rust.
    import json
    path=c.work/'stock/kernel/style/examples/retained_style.rs'
    shutil.copy('shared/oracle/retained.rs',path)
    try:
        data=c.cargo('stock','run','-p','exact-kernel-style','--example',path.stem,env=env)
        count,counts=data.split(' ',1)
        n=int(count)
        accepted=json.loads(counts)
        assert n>=1_000_000 and len(accepted)==4 and all(0<x<n for x in accepted)
        print('resolved comparisons',n,accepted,flush=True)
        return dict(rounds=n,seed='5e1ec7ed',nonempty=accepted[0],equal=accepted[1],
                    changed=accepted[2],text_pixels=accepted[3])
    finally:
        path.unlink()
