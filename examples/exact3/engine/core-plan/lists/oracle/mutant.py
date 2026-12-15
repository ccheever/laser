import os,subprocess,tempfile,sys
from pathlib import Path
from source import source
from replay import suite
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
    path=Path(tmp)/'fault.lsrk'
    path.write_text(source()+suite())
    sys.exit(subprocess.call([os.environ['LASER'],'test',path],cwd=tmp))
