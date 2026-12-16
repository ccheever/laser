import os, subprocess, sys, tempfile
from pathlib import Path
from replay import program
from extra import example,directives

with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
    path=Path(tmp)/'cases.lsrk'
    make={'named':example,'build':directives}.get(sys.argv[1] if len(sys.argv)>1 else '',program)
    path.write_text(''.join(make()))
    sys.exit(subprocess.call([os.environ['LASER'],'test',path,'--pilot-fuel','200000000']))
