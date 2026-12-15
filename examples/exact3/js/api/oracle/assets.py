"""Refuse additional mutations with the full Wasm fixtures from the Rust oracle."""
import hashlib
import json
import os
from pathlib import Path
import shlex
import subprocess

name = Path.cwd().name
short = {'intl-pack':'jp','intl-collator':'jc'}[name]
work = Path(os.environ['CARGO_TARGET_DIR']).resolve() / ('k-'+name)
laser = os.environ['LASER']
os.environ['TMPDIR'] = str(work)
os.environ['PATH'] = str(work)+os.pathsep+os.environ['PATH']
ref = work/'ref/js/intl-pack'
src = work/(short+'.lsrk')
output = work/'asset_change.wasm'
mutant = work/'asset_change.lsrk'
code = src.read_text()
evidence = Path('evidence.json')
e = json.loads(evidence.read_text())
assert hashlib.sha256(code.encode()).hexdigest()==e['source_sha256']
report = dict(commands=[],refused=[])
def run(*args):
    report['commands'].append(shlex.join(map(str,args)).replace(str(work),'$WORK').replace(laser,'$LASER'))
    return subprocess.run(args,capture_output=True,text=True)
for line in Path('oracle/assets.tsv').read_text().splitlines():
    before, after = line.split('\t')
    assert code.count(before)==1, before
    mutant.write_text(code.replace(before,after))
    compiled = run(laser,'build',mutant,'--lean','--release','--target=wasm32',
                   '--wasm-ld-arg','-z','--wasm-ld-arg','stack-size=1048576','-o',output)
    assert compiled.returncode==0, compiled.stderr
    result = run('node','oracle/full.js',output,ref)
    # Only a mismatch in the recorded result counts. Build and loader failures
    # are errors in the check itself.
    mismatch = [s for s in result.stderr.splitlines() if s.startswith('Error: ')]
    assert result.returncode and mismatch, (before,result.stdout,result.stderr)
    detail=mismatch[0].removeprefix('Error: ')
    if short=='jc':
        assert detail in Path('oracle/native.txt').read_text().splitlines(),detail
    else:
        step, length = map(int,detail.split())
        assert 0<=step<e["wasm32"]["full_assets"]
    report['refused'].append(dict(mutation=line,witness=detail))
    print('asset refused',before,flush=True)
e['rung2_assets']=report
evidence.write_text(json.dumps(e,indent=2)+'\n')
