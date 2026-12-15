"""Refuse additional mutations with the full Wasm fixtures from the Rust oracle."""
import re
import json
import os
from pathlib import Path
import sys, shlex
import subprocess

name = Path.cwd().name
short = {'intl-pack':'jp','intl-collator':'jc'}[name]
work=Path(sys.argv[1])
laser = os.environ['LASER']
os.environ['TMPDIR'] = str(work)
os.environ['PATH'] = str(work)+os.pathsep+os.environ['PATH']
ref = work/'ref/js/intl-pack'
src = work/(short+'.lsrk')
output = work/'asset_change.wasm'
mutant = work/'asset_change.lsrk'
code = src.read_text()
assert code==re.sub(r'^from .*\n','',('\n'.join(Path(f).read_text() for f in Path('oracle/modules').read_text().split()) + ('\n'+Path('baked.lsrk').read_text()+Path('entry.lsrk').read_text() if short=='jp' else '')),flags=re.M)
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
        assert 0<=step<int(sys.argv[2])
    report['refused'].append(dict(mutation=line,witness=detail))
    print('asset refused',before,flush=True)
(work/'assets.json').write_text(json.dumps(report,indent=2)+'\n')
