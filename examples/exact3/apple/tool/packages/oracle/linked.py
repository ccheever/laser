"""Build a single linked archive so the two groups share one base and runtime."""
import hashlib
import os
import re
import shutil
import sys
from pathlib import Path

def graph(work):
    os.environ['AT_WORK']=str(work)
    root=Path(__file__).resolve().parents[2]
    cwd=Path.cwd()
    sys.path.insert(0,str(root/'oracle'))
    try:
        os.chdir(root)
        import combined
        from graph import projection
        original=combined.declarations
        try:
            combined.declarations=lambda p,t:projection(p,t,original)
            return combined.graph(['symbols','packages'])
        finally:
            combined.declarations=original
    finally:
        os.chdir(cwd)
        sys.path.pop(0)

def build(work,laser,run):
    source,paths=graph(work)
    link=work/'linked'
    link.mkdir(exist_ok=True)
    shutil.copyfile('../types.lsrk',link/'types.lsrk')
    (link/'packages.lsrk').write_text(source)
    log=run([laser,'build','linked/packages.lsrk','--release','--lean',
             '--static-lib','libpackages.a','--emit-abi','abi'])
    a,t=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
    import route_probe
    routes=route_probe.compare()
    assert routes['archive_source_sha256']==hashlib.sha256(source.encode()).hexdigest()
    return dict(route_comparison=routes,approved=a,residual=t-a,source_sha256=hashlib.sha256(source.encode()).hexdigest(),
                sources=paths,groups=['symbols','packages'])
