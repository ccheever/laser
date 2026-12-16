"""Recheck failed library cases with a real main tree in a fresh overlay."""
import json
import os
from pathlib import Path
import re
import subprocess
import suite

base = Path(os.environ['POLICY_BUILD']) / 'retry'
suite.base = base
suite.dest = base / 'workspace'
suite.sources = suite.dest / 'loop/src'
base.mkdir(exist_ok=True)
suite.install('stock')

def git(*args):
    return subprocess.check_output(['git', *args], cwd=suite.dest, text=True).strip()

if not git('branch', '--list', 'main'):
    revision = git('-c', 'user.name=Policy fixture', '-c', 'user.email=fixture@example.invalid',
                   'commit-tree', git('write-tree'), '-m', 'Pinned source fixture')
    git('update-ref', 'refs/heads/main', revision)
git('symbolic-ref', 'HEAD', 'refs/heads/main')
assert git('rev-parse', 'main^{tree}') == git('rev-parse', 'HEAD^{tree}') == git('write-tree')
census = os.environ.get('POLICY_CENSUS') == '1'
cases = ['defects_census'] if census else Path('oracle/retry-cases').read_text().splitlines()
direct = os.environ.get('POLICY_DIRECT') == '1'
if direct:
    cases = Path('oracle/direct-cases').read_text().splitlines()
extra = os.environ.get('POLICY_EXTRA') == '1'
if extra:
    cases = Path('oracle/extra-cases').read_text().splitlines()
target = ['--test','defects_census'] if census else ['--lib']
label = 'census' if census else ('direct' if direct else 'retry')
if extra:
    label = 'extra'
args = ['cargo','test','--offline','--locked','-p','exact-loop',*target,'--',
        '--exact',*cases,'--test-threads=1']
env = dict(os.environ,CARGO_PROFILE_TEST_DEBUG='0',CARGO_TARGET_DIR=str(base/'tests'))
result = {'command':' '.join(args)}
if direct:
    pinned=Path(subprocess.check_output(['rustup','which','cargo'],text=True).strip())
    env['PATH']=str(pinned.parent)+os.pathsep+env['PATH']
    result['path_prefix']='dirname of rustup which cargo'
    result['cargo']=subprocess.check_output(['cargo','--version'],env=env,text=True).strip()
    result['rustc']=subprocess.check_output(['rustc','--version'],env=env,text=True).strip()
for kind in ['stock','adapter']:
    suite.install(kind)
    log = base / (kind+'-'+label+'.log')
    with log.open('w') as stream:
        status = subprocess.run(args,cwd=suite.dest,env=env,stdout=stream,stderr=subprocess.STDOUT)
    data = log.read_text()
    answers = dict(re.findall(r'^test (\S+) \.\.\. (ok|FAILED)',data,re.M))
    assert set(answers)==set(cases), data[-600:]
    result[kind] = {'exit':status.returncode,'cases':answers}
    print(kind,result[kind],flush=True)
Path('oracle',label+'.json').write_text(json.dumps(result,indent=2)+'\n')
raise SystemExit(max(result[kind]['exit'] for kind in ['stock','adapter']))
