"""Capture the unmodified visual test inputs after the adapter suite."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
from suite import tree, original, root, work

here=Path(__file__).resolve().parent
tests=tree/'contract/cli/tests'
trace=root/'visual.jsonl'
target=tests/'gallery_visual_oracle.rs'
stock=(original/'contract/cli/tests/it/visual.rs').read_text()
body='#[path="support/core_runner.rs"] pub(crate) mod exact_runner;\nmod visual {\n'
body+=stock+'\n'+(here/'visual.in').read_text()+'\n}\n'
helper=here.parents[1]/'oracle/adapter/compiler.py'
env=dict(os.environ,TMPDIR=str(root),CARGO_TARGET_DIR=str(tree/'target'),
         CLI_VISUAL_TRACE=str(trace),CARGO_PROFILE_TEST_DEBUG='0',
         CLI_WORK=str(work),RUSTC_WRAPPER=str(helper))
env.pop('CARGO_MANIFEST_DIR',None)
trace.write_text('')
with target.open('x') as f:
    f.write(body)
try:
    subprocess.run(['cargo','test','--offline','--locked','-p','contract','--test',
                    'gallery_visual_oracle','--','--test-threads=1'],cwd=tree,env=env,check=True)
finally:
    target.unlink()
rows=[json.loads(line) for line in trace.read_text().splitlines()]
expected={'visual::'+x for x in re.findall(r'#\[test\]\s*fn (\w+)\(',stock)}
assert expected=={row[0] for row in rows}
if sys.argv[1:]!=['--record']:
    assert trace.read_bytes()==(here/'visual/compile.jsonl').read_bytes()
print('visual inputs',len(rows),'cases',len(expected),'accepted',sum(r[2]['accepted'] for r in rows))
