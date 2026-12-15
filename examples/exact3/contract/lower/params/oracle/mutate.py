"""kmutate copies this group. Resolve frozen dependencies against the original."""
from pathlib import Path
import os, subprocess, sys
from join import body,root
import runpy
os.environ['RUST_TREE']=os.environ.get('RUST_TREE',os.environ.get("LANE_ROOT","")+'/rust')
import check
lead=runpy.run_path(str(Path(os.environ['CL_LEAD'])/'oracle/join.py'))
check.work=Path.cwd()
source=lead['library']()+'\n'+body(standalone=True)
test=check.replay((root/'oracle/vectors.tsv').read_text())[0]
print(check.parity('compare',source+test))
