"""Check promised names against the merged game/core providers."""
import os, re, subprocess
from pathlib import Path
root=Path(__file__).resolve().parent
core=root.parent.parent/'core'
contract=(core/'README.md').read_text()
published=set()
for path in core.rglob('*.lsrk'):
    if not {'vendor','oracle','repro'} & set(path.relative_to(core).parts):
        published.update(re.findall(r'(?m)^(?:pub )?fn (gc_\w+)\(',path.read_text()))
for p in sorted(root.glob('*.lsrk')):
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
