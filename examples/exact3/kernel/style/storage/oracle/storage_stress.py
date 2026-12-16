"""Generate full stock comparison rounds for the published storage records."""
import shutil
from pathlib import Path


def compare_rows(c,env,count=1_000_000):
    path=c.work/'stock/kernel/style/examples/storage_rounds.rs'
    shutil.copy('storage/oracle/rounds.rs',path)
    try:
        log=c.cargo('stock','run','-p','exact-kernel-style','--example','storage_rounds','--',str(count),env=env)
        assert int(log)==count
        print('retained storage comparisons',count,flush=True)
        return dict(rounds=count,seed='5ca10031',ids=256,blocks=4)
    finally:
        path.unlink()
