"""Run a group's committed oracle vectors on freestanding wasm32 for kmutate."""
import json
import re
import sys
from pathlib import Path
sys.path.insert(0,'oracle')
sys.argv.append('mutant')
import group
import run

raw=group.setup()
rows=(group.oracle/'vectors.txt').read_text().splitlines()
code=group.check_code(rows)
names=re.findall(r'^pub fn (test_fh_group_\d+)\(',code,re.M)
assert names
(run.work/'portable.lsrk').write_text(raw+'\n'+code)
(run.work/'tests.json').write_text(json.dumps(names))
run.run('rung2',run.laser,'build','portable.lsrk','--lean','--target=wasm32')
report=json.loads(run.run('rung2','node',Path('oracle/portable.cjs').resolve()))
assert report['passed']==len(names)
print(len(rows),'vectors',report)
