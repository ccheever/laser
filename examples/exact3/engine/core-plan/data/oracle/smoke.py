import os, subprocess
from pathlib import Path
from source import implementation
dst=Path(os.environ['TMPDIR'])/'private.lsrk'
dst.write_text(implementation()+Path('oracle/private.lsrk').read_text())
raise SystemExit(subprocess.call([os.environ['LASER'],'test',str(dst),'--json']))
