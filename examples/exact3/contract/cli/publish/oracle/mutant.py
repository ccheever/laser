"""One unmodified replay per seeded mutation. No Cargo or reference regeneration."""
from check import root,work,source,replay,laser
from pathlib import Path
import subprocess,tempfile,resource
# A comparison fault can remove the only exit of a native loop.
resource.setrlimit(resource.RLIMIT_CPU,(15,16))
with tempfile.TemporaryDirectory(dir=work) as d:
    p=Path(d)/'mutated.lsrk'
    p.write_text(source(root)+'\n'+replay())
    raise SystemExit(subprocess.call([laser,'test',p]))
