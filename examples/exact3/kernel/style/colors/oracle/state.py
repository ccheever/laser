from pathlib import Path
import hashlib, shutil

def compare(c,env):
    rows=None
    for folder in ("stock","integrated"):
        p=c.work/folder/"kernel/style/examples/colors_state.rs"
        shutil.copy(Path(__file__).with_name("state.inc"),p)
        log=c.cargo(folder,"run","-p","exact-kernel-style","--example",p.stem,env=env if folder=="integrated" else None)
        observed=log.splitlines()
        if rows is None:
            rows=observed
        else:
            assert len(rows)==len(observed)>0
            for i,(a,b) in enumerate(zip(rows,observed)):
                assert a==b,(i,a,b)
    return dict(seed="3513a47b",operations=len(rows),sha256=hashlib.sha256(log.encode()).hexdigest())
