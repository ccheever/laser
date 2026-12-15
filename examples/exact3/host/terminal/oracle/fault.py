from pathlib import Path
import os
import subprocess
import sys
import tempfile
from subset import subset

root=Path(".")
files=sorted(root.glob('vendor/*/**/*.lsrk'))+sorted(root.glob('*.lsrk'))
code="\n".join(f.read_text() for f in files)
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
    path=Path(d)/"fault.lsrk"
    path.write_text(subset(code,Path("oracle/vectors.txt").read_text(),sys.argv[1]))
    sys.exit(subprocess.call([os.environ["LASER"],"test",path]))
