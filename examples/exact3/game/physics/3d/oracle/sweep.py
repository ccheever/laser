"""Build the current file from the sweep in its unmodified group and run every vector."""
import sys,os
from pathlib import Path
name=Path(sys.argv[2])
mutant=name.read_text()
os.chdir(sys.argv[1])
sys.path.insert(0,'oracle')
from check import root,build,laser,run,wasm_linker
from join import library
group=name.parent
probe=(group/'oracle/replay.lsrk').read_text()
if str(group)=='broad':
    helper=Path("bodies/oracle/replay.lsrk").read_text()
    probe=helper[:helper.index("fn p3_bt_state")]+helper[helper.index("fn p3_bt_input"):helper.index("fn p3_bt_properties")]+(group/"oracle/resident.lsrk").read_text()+"\n"+probe
groups=(group/'oracle/providers').read_text().split()+[str(group)]
base=library(groups=groups,extra=probe)
before=name.read_text()
assert base.count(before)==1
code=base.replace(before,mutant)+'\n'+probe
(build/'sweep.lsrk').write_text(code)
wasm_linker()
profile="--release" if sys.argv[3:]==["release"] else "--dev"
run(laser,'build','sweep.lsrk','--target=wasm32','--lean',profile,'-o','sweep.wasm')
vec=group/'oracle/vectors.txt'
assert int(run('node',root/'oracle/group.mjs','sweep.wasm',vec.resolve(),'p3_probe_'+str(group)))==len(vec.read_text().splitlines())
