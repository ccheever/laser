"""Run only the committed-vector stage in kmutate's disposable copy."""
from pathlib import Path
import os
import re
import subprocess

work = Path(os.environ['FRAME_FIXTURE'])
paths = Path('sources.order').read_text().split()
unit = '\n'.join([(work/'types.lsrk').read_text()] + [Path(p).read_text() for p in paths])
unit = re.sub(r'^from .*','',unit,flags=re.M)
Path('tests.lsrk').write_text(unit+(work/'suite.lsrk').read_text())
subprocess.run([os.environ['LASER'],'build','tests.lsrk','--release','--lean',
                '--target=wasm32','-o','tests.wasm'],check=True)
subprocess.run(['node',work/'wasm.js'],check=True)
