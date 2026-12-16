"""Use Cargo's active artifact graph, including the pinned per-unit layout."""
import json
import os
from pathlib import Path
import subprocess
import sys
s=Path(os.environ['EA_BUILD'])
log,src,out,*crates=sys.argv[1:]
libs={}
dirs=set()
for line in (s/log).read_text().splitlines():
    obj=json.loads(line)
    if obj['reason']!='compiler-artifact': continue
    for name in obj['filenames']:
        path=Path(name)
        if path.suffix in ('.so','.dylib','.rlib','.dll'):
            dirs.add(path.parent)
        if path.suffix=='.rlib': libs[obj['target']['name']]=path
args=['rustc','-Cpanic=abort','--edition=2021','-O','oracle/'+src+'.rs','-o',s/out]
if src in ("probe","fixtures"): args+=["--cfg","exact_canvas_draw","--cfg","exact_native"]
for p in sorted(dirs): args+=['-L','dependency='+str(p)]
for crate in crates: args+=['--extern',crate+'='+str(libs[crate])]
if src in ('main','generated'): args+=['-C','link-arg='+str(s/'api.o')]
subprocess.run(args,check=True)
