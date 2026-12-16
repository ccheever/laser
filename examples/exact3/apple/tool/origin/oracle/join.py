"""Resolve the lead's production order in a private working directory."""
import json, os, shutil, sys
from pathlib import Path
import hashlib
work=Path(os.environ['ORIGIN_WORK'])/'providers'
work.mkdir(exist_ok=True)
os.environ['AT_WORK']=str(work)
sys.path.insert(0,str(Path.cwd().parent/'oracle'))
os.chdir('..')
from combined import graph
from assemble import catalogue
groups=['symbols','selection','admission','origin']
source,paths=graph(groups)
source+=catalogue(Path.cwd()/"origin")
(work/'provider.lsrk').write_text(source)
shutil.copyfile('types.lsrk',work/'types.lsrk')
info=dict(groups=groups,paths=len(paths),sha256=hashlib.sha256(source.encode()).hexdigest())
(work/'order.json').write_text(json.dumps(info))
print(info)
