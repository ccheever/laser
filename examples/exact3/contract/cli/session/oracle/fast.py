"""Run the Pilot cases that reach this implementation before compiling Wasm."""
import os
from pathlib import Path
import re
import subprocess

import join

here = Path.cwd()
name = os.environ['SESSION_MODULE']
text = join.join(here, here)
for part in 'state observe_vectors session_vectors private limits cache_limits callbacks ownership'.split():
    text += '\n' + Path('oracle', part+'.lsrk').read_text()
if name == 'overlays':
    text += '\n' + Path('oracle/contracts.lsrk').read_text()
Path('mutant.lsrk').write_text(text)
definitions = r'(?m)^(?:pub )?fn (\w+)\('
reached = set(re.findall(definitions,Path(name+'.lsrk').read_text()))
parts = re.split(definitions,text)
calls = {fn:set(re.findall(r'\b(\w+)\(',body)) for fn,body in zip(parts[1::2],parts[2::2])}
while True:
    add = {fn for fn,edges in calls.items() if edges & reached} - reached
    if not add:
        break
    reached.update(add)
cases = sorted(fn for fn in reached if fn.startswith('test_'))
assert cases,name
subprocess.run([Path(os.environ['CARGO_TARGET_DIR'])/'session-pilot/replay',*cases],check=True)
