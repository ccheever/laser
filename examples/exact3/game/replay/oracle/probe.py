"""Run the vector batches linked to one module in a kmutate copy."""
import os, re, sys
from pathlib import Path
os.environ['S']=os.environ['R']=str(Path.cwd())
from check import batches, joined, reachable, laser, run

source=joined()+Path('oracle/replay.lsrk').read_text()+Path('oracle/pins.lsrk').read_text()
functions=set(re.findall(r'(?m)^(?:pub )?fn (\w+)',Path(sys.argv[1]).read_text()))
tests=batches(Path('oracle/vectors.txt').read_text())
roots=[]
for family in tests:
    root='gr_check_'+family
    used=set(re.findall(r'(?m)^(?:pub )?fn (\w+)',reachable(source,root)))
    if used & functions: roots.append(family)
assert roots
helper='fn gr_linked() -> bool:\n\treturn '+ ' and '.join('gr_check_'+f+'(b"")' for f in roots)+'\n'
src=Path('probe.lsrk')
src.write_text(reachable(source+'\n'+helper,'gr_linked').replace(helper,'')+''.join(tests[f] for f in roots))
print(run(laser,'test',src))
