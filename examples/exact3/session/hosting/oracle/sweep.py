import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
from render import replay

with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as tmp:
    d=Path(tmp)
    shutil.copy("../types.lsrk",d)
    for f in Path("sources.order").read_text().split():
        shutil.copy(f,d)
    names=[Path(f).name for f in Path("sources.order").read_text().split() if not f.startswith("vendor/")]
    (d/"vectors.lsrk").write_text("\n"+replay())
    command='cat '+" ".join(names)+' vectors.lsrk > cases.lsrk && "$LASER" test cases.lsrk --pilot-fuel 200000000 --json'
    for name in sys.argv[1:] or names:
        subprocess.run(["kmutate",str(d/name),"--root",tmp,"--run",command,"--out",str(Path.cwd()/"oracle"/(name+".tsv"))],check=True)
