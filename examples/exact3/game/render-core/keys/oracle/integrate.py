"""Exercise the real production join without publishing other groups' evidence."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

group = Path.cwd()
root = group.parent
sys.path[:0] = [str(root/'oracle'), str(root/'oracle/adapter')]
import join
import overlay
import baked
import bypass
from key_routes import witnesses, changes, facade
bypass.replacements.update(changes)

target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
rust = Path(os.environ['RUST_TREE']).resolve()
laser = os.environ['LASER']
work = join.work = Path(tempfile.mkdtemp(prefix='keyjoin.', dir=target))
print('Integration logs in', work, flush=True)
os.environ['TMPDIR'] = str(work)
commands = []

def run(*cmd, cwd=work, label=None, env=None, fault=None):
    argv = list(map(str,cmd))
    p = subprocess.run(argv,cwd=cwd,text=True,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (work/(label or f'log{len(commands)}')).write_text(p.stdout)
    short = ' '.join(argv)
    for path,key in [(work,'work'),(target,'CARGO_TARGET_DIR'),(rust,'RUST_TREE'),(root,'root'),(laser,'LASER')]:
        short = short.replace(str(path),'$'+key)
    commands.append(dict(command=short,exit=p.returncode,fault=fault))
    if fault is not None:
        marker = 'REPLACED '+fault[8:] if fault.startswith('replace_') else 'BYPASSED '+fault
        assert p.returncode and marker in p.stdout, (fault,p.stdout[-1000:])
    elif p.returncode:
        raise SystemExit(short+'\n'+p.stdout[-3000:])
    return p.stdout

groups, _ = join.manifest()
joined = join.join(groups)
_, expected = facade(run, work, rust, 'original', os.environ.copy())
tree, digest = overlay.prepare(run,work,rust,target,laser,trace=True)
assert (tree/'game/render-core/src/baked.rs').read_bytes() == (rust/'game/render-core/src/baked.rs').read_bytes()
os.environ['CARGO_TARGET_DIR'] = str(target/'keys-integration')
print('Testing unmodified programs',flush=True)
log = run('cargo','test','--offline','--locked','--no-fail-fast','-p','exact-game-render-core',
          '-p','exact-game-2d','--','--test-threads=2',cwd=tree/'game',label='adapter.log')
results = re.findall(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored', log)
assert results and 'Doc-tests exact_game_2d' in log
bun = run('bun','--version').strip()
assert 'test suite::every_test_file_is_registered ... ok' in log or 'test every_test_file_is_registered ... ok' in log
cases = {}
for name,n in [('keys',8),('key_refusals',7),('track_text',7)]:
    cases[name]=re.findall(r'test '+name+r'::([\w:]+)(?: - should panic)? \.\.\. ok',log)
    assert len(cases[name])==n, (name,cases)
print('Cargo results',results,flush=True)
bypasses,replacements=witnesses(run,work,tree,log,expected)
cases['baked_probe'] = baked.check(run,work,tree,laser,log)
report = dict(bun=bun,commands=commands,archive_sha256=digest,source_sha256=joined['sha256'],
              packages=['exact-game-render-core','exact-game-2d'],programs=len(results),
              passed=sum(int(a) for a,b in results),ignored=sum(int(b) for a,b in results),
              cases=cases,refused_bypasses=bypasses,refused_replacements=replacements,lean={k:joined[k] for k in ['native64','wasm32']})
(work/'integration.json').write_text(json.dumps(report,indent=2)+'\n')
if len(sys.argv)==1:
    path=group/'evidence.json'
    data=json.loads(path.read_text())
    data['rungs']['3']=report
    path.write_text(json.dumps(data,indent=2)+'\n')
