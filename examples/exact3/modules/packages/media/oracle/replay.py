"""Test committed vectors in a kmutate copy. Select by static K call reachability."""
import os
from pathlib import Path
import re
import subprocess

# The unchanged copy runs all tests. For a single edited definition we can omit
# tests with no path to it and unused helpers (including Base's Unicode tables).
unit = os.environ.get('MUT_UNIT')
original = Path(os.environ['MUT_BEFORE']).read_text() if unit else ''
from subset import items, reachable
code = {}
changed = set()
for file in Path('order').read_text().split():
    src = Path(file+'.lsrk').read_text()
    src = re.sub('^from .*','',src,flags=re.M)
    defs = dict(items(src))
    if file+'.lsrk' == unit:
        before = dict(items(original))
        changed = {key for key in defs if defs[key]!=before.get(key)}
    assert not code.keys() & defs.keys()
    code.update(defs)
tests = dict(items(Path('oracle/vectors.txt').read_text()))
code.update(tests)
closure=reachable(code)
chosen=[key for key in tests if not changed or closure([key]) & changed]
if not chosen or os.environ.get("MUT_ALL"):
    chosen=list(tests)
live=closure(chosen+list(changed))
program='\n'.join(('@export_abi\n' if key in tests else '')+src for key,src in code.items() if key in live)
Path('replay.lsrk').write_text(program.expandtabs(2))
subprocess.run([os.environ['LASER'],'build','replay.lsrk','--lean','--target=wasm32',
                '--wasm-ld-arg','-zstack-size=1048576','-o','test.wasm'],check=True)
count=subprocess.check_output(['node',Path(__file__).with_name('wasm.js')],text=True)
assert int(count)==len(chosen)>0
