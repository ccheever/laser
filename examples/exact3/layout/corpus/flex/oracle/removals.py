"""Exercise the two ignored, offline solver-removal integration targets."""
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import shutil
import tomllib

from check import COMMANDS, OUT, RUST, build_owner, integrated_code, join, layout, native, run
from workspace import adapter

groups=['styles','generator','engine','captures','computed','ledger','controls','blocks','columns','grid','flex']
# Select every overlay installed by this checkout.
for name in ('position','replaced','equivalence'):
    if Path(name,'join.txt').is_file(): groups.append(name)
src=OUT/'corpus.lsrk'
src.write_text(integrated_code(groups))
results=dict(compiler_pin=os.environ['K_PIN'],exact3_pin=os.environ['EXACT3_PIN'],
             commands=COMMANDS,native=native(src),owner=build_owner(layout()+join(['frames/measurements.lsrk'])),
             sha256=hashlib.sha256(src.read_bytes()).hexdigest())
root=adapter()
results['inline']=runpy.run_path('inline/oracle/overlay.py')['attach'](root)
# The unmodified seed runner resolves transitive manifests relative to
# its own workspace root. Give it physical dependency directories.
workspace=OUT/'private'
shutil.copytree(RUST,workspace,dirs_exist_ok=True,ignore=shutil.ignore_patterns('.git','target'))
shutil.copytree(root/'layout/corpus',workspace/'layout/corpus',dirs_exist_ok=True)
tests=workspace/'layout/corpus/tests'
rules={}
for sub in ('flex-seeds','grid-seeds'):
    rules.update(tomllib.loads((tests/sub/'rules.toml').read_text()))
env={'LC_LIB':str(OUT),'RUSTFLAGS':f'-Lnative={OUT}','CARGO_TARGET_DIR':str(OUT/'adapter-target')}
for name,drawn in [('flex_rule_removals',False),('flex_draw_removals',True)]:
    original=RUST/'layout/corpus/tests'/(name+'.rs')
    assert original.read_bytes()==(tests/original.name).read_bytes()
    status,log=run('cargo','test','--offline','--locked','-p','exact-layout-corpus','--test',name,
                   '--','--ignored','--nocapture','--test-threads=1',cwd=workspace,env=env,failure=None)
    (OUT/(name+'.log')).write_bytes(log)
    selected=sorted(k for k,v in rules.items() if (v['families']==['drawn'])==drawn)
    seen=[k for k in selected if re.search(rb'(?:^|[ .])'+re.escape(k.encode())+rb': \d+',log,re.M)]
    results[name]=dict(exit=status,passed=log.count(b'test result: ok. 1 passed;'),expected=len(selected),seen=seen)
    print(name,results[name],flush=True)
    if status:print(log[-2200:].decode(errors='replace'))
Path('flex/removals.json').write_text(json.dumps(results,indent=2)+'\n')
for name in ('flex_rule_removals','flex_draw_removals'):
    r=results[name]
    assert r['exit']==0 and r['passed']==1 and len(r['seen'])==r['expected']>0,name
