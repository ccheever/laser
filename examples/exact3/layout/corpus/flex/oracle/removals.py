"""Exercise the two ignored, offline solver-removal integration targets."""
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import shutil
import tomllib
import sys

from check import INTEGRATED_GROUPS, COMMANDS, OUT, RUST, build_owner, integrated_code, join, layout, native, run
from workspace import adapter

src=OUT/'corpus.lsrk'
src.write_text(integrated_code(INTEGRATED_GROUPS))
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
# Report all out-of-date source anchors, even when the Rust test stops
# on the first one. Always run the complete original targets below.
results['missing_anchors']={}
for name,rule in rules.items():
    for f,old,_ in rule['remove']:
        path=Path('layout',rule.get('package','flex'),'src',f)
        hits=(workspace/path).read_text().count(old)
        if hits!=1:
            results['missing_anchors'][name]=dict(path=str(path),hits=hits,source=old)
env={'LC_LIB':str(OUT),'RUSTFLAGS':f'-Lnative={OUT}','CARGO_TARGET_DIR':str(OUT/'adapter-target')}
# The upstream seed workspace copies effects.rs, but omits this other
# compile-time input. Stage the unmodified pin before compiling corpus.
fixture=Path('layout/parity/replaced-clamp-contexts.tsv')
wrapper=OUT/'stage-input'
wrapper.write_text(f"""#!{sys.executable}
import os,sys,shutil
from pathlib import Path
cwd=Path.cwd()
if cwd.parent==Path({str(OUT)!r}) and cwd.name.startswith('flex-rule-'):
    src=Path({str(RUST/fixture)!r})
    dst=cwd/{str(fixture)!r}
    if not dst.exists(): shutil.copyfile(src,dst)
    assert dst.read_bytes()==src.read_bytes()
os.execv(sys.argv[1],sys.argv[1:])
""")
wrapper.chmod(0o755)
env['RUSTC_WORKSPACE_WRAPPER']=str(wrapper)
results['added_input']={str(fixture):hashlib.sha256((RUST/fixture).read_bytes()).hexdigest()}
if sys.argv[1:] == ['named']:
    from named import audit
    raise SystemExit(audit(workspace, rules, env, results))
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
