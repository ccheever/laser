"""Run the vector batches linked to one module in a kmutate copy."""
import os, re, sys
from pathlib import Path
os.environ['S']=os.environ['R']=str(Path.cwd())
from check import batches, joined, reachable, laser, run

source=joined()+Path('oracle/replay.lsrk').read_text()+Path('oracle/pins.lsrk').read_text()
functions=set(re.findall(r'(?m)^(?:pub )?fn (\w+)',Path(sys.argv[1]).read_text()))
tests=batches(Path('oracle/vectors.txt').read_text())
# Determine the transitive callers once for the whole join.
affected=functions.copy()
edges={name:set(re.findall(r'\b(\w+)\(',body)) for name,body in
       re.findall(r'^(?:pub )?fn (\w+)(.*?)(?=^(?:pub )?fn |\Z)',source,re.M|re.S)}
while True:
    more={fn for fn,calls in edges.items() if affected & calls} - affected
    if not more: break
    affected.update(more)
roots=[]
for family in tests:
    root='gr_check_'+family
    if root in affected: roots.append(family)
assert roots
helper='fn gr_linked() -> bool:\n\treturn '+ ' and '.join('gr_check_'+f+'(b"")' for f in roots)+'\n'
src=Path('probe.lsrk')
src.write_text(reachable(source+'\n'+helper,'gr_linked').replace(helper,'')+''.join(tests[f] for f in roots))
if '--run' in sys.argv:
    data=src.read_text().replace('@export_abi\n','')
    entries=re.findall(r'pub fn (test_gr_\w+)\(',data)
    assert entries
    checks=''.join(f'\tif not {name}(): return 0\n' for name in entries)
    src.write_text(data+'\npub fn gr_vector_probe() -> u32:\n'+checks+'\treturn 1\n')
    assert run(laser,'run',src,'--entry','gr_vector_probe').strip()=='1'
else:
    print(run(laser,'test',src))
