from pathlib import Path
import os
import subprocess
import sys
import tempfile
from subset import subset
from modules import local

root=Path(".")
files=sorted(root.glob('vendor/*/**/*.lsrk'))+sorted(root.glob('*.lsrk'))
code=local("\n".join(f.read_text() for f in files))
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
    path=Path(d)/"fault.lsrk"
    vectors=Path("oracle/vectors.txt").read_text()
    if sys.argv[1]=="--all":
        from replay import replay
        path.write_text(code+"\n"+replay(vectors))
    else:
        path.write_text(subset(code,vectors,sys.argv[1]))
    status=subprocess.call([os.environ["LASER"],"test",path])
    if not status and sys.argv[1]=="host":
        from native_fault import host_answer
        status=int(not host_answer(code,d))
    sys.exit(status)
