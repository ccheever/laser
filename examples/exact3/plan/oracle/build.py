"""Build native and Wasm modules using only K checkout files and the supplied tools."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

import groups

work = Path(tempfile.mkdtemp(dir=os.environ['TMPDIR'],prefix='plan-native.'))
print(work,flush=True)
paths = groups.sources()
(work/'sources').write_text(''.join(f'{p.relative_to(groups.src)}\n' for p in paths))
(work/'all.lsrk').write_text(groups.combine(paths))
subprocess.run([sys.executable,groups.src/'oracle/records.py',work/'all.lsrk'],cwd=work,check=True)
imports = json.loads((work/'imports.json').read_text())
print('Referenced integer records', len(imports['used']),flush=True)
for name,args in [('imported',['--target=native64']),('all',['--target=native64'])]:
    subprocess.run([os.environ['LASER'],'build',name+'.lsrk',*args,'--lean','--release',
                    '--emit-abi',name+'abi','--static-lib','lib'+name+'.a'],cwd=work,check=True)
# The shared records import on both targets; the join of everything else
# (constants, sums, group-private records and functions) is all.lsrk.
for name in ['imported','all']:
    subprocess.run([os.environ['LASER'],'build',name+'.lsrk','--target=wasm32','--lean','--release',
                    '-o',name+'.wasm'],cwd=work,check=True)
