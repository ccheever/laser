"""Check promised names against the merged game/core providers."""
import json, os, re, subprocess
from pathlib import Path
root=Path(__file__).resolve().parent
core=root.parent.parent/'core'
contract=(core/'README.md').read_text()
published=set()
for path in core.rglob('*.lsrk'):
    if not {'vendor','oracle','repro'} & set(path.relative_to(core).parts):
        published.update(re.findall(r'(?m)^(?:pub )?fn (gc_\w+)\(',path.read_text()))
for p in sorted(root.glob('*.lsrk')):
    if p.stem in {'history','fix2','codec','helpers','refusals'}:
        continue
    name=re.search(r'gc_sim_\w+',p.read_text())[0]
    assert name in contract and name not in published, name
    check=subprocess.run([os.environ['LASER'],'check',p],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    assert check.returncode and 'LSR0102' in check.stdout and name in check.stdout,check.stdout
    print(p.name, next(line.strip() for line in check.stdout.splitlines() if 'LSR0102' in line))

# These two earlier reductions now name private operations over the
# history provider's GcSim. Revisit their use when a public bridge lands.
for file, name in [('sim', 'gc_sim_lifetime'), ('checkpoints', 'gc_sim_checkpoint')]:
    src = (core/'history'/(file+'.lsrk')).read_text()
    assert re.search(r'(?m)^fn '+name+r'\([^\n]*s: GcSim\)', src), name
    print(name, 'private operation over GcSim')

# The inspector has a working public route under another name.
assert 'gc_saves_inspect' in published
assert 'gc_saves_inspect(' in (root.parent/'encoding.lsrk').read_text()
for file, owner, name in [('history','checkpoints','gc_checkpoint_open'),
                          ('fix2','sim','gc_sim_step')]:
    src=(core/'history'/(owner+'.lsrk')).read_text()
    assert re.search(r'(?m)^fn '+name+r'\([^\n]*: GcSim',src)
    assert not re.search(r'(?m)^pub fn '+name+r'\(',src)
    check=subprocess.run([os.environ['LASER'],'check',root/(file+'.lsrk')],
                         text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    assert check.returncode and 'LSR0102' in check.stdout and name in check.stdout
    print(file,name,'private over GcSim')
check=subprocess.run([os.environ['LASER'],'check',root/'codec.lsrk'],
                     text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
assert check.returncode and all(term in check.stdout for term in ('LSR0203','LSR1003','Event.kind'))
print('codec.lsrk', 'nested sum rejected at public slice boundary')
for file in ('helpers','refusals'):
    p=subprocess.run([os.environ['LASER'],'test','--json','--native-timeout-ms','3600000',
                      root/(file+'.lsrk')],text=True,stdout=subprocess.PIPE)
    result=json.loads(p.stdout)
    entry,=result['entries']
    if file=='helpers':
        assert p.returncode and entry['status']=='rejected' and 'no zero-arg' in entry['error']
    else:
        assert not p.returncode and result['passed']==1 and result['ok']
    print(file,entry['status'],result['passed'])
