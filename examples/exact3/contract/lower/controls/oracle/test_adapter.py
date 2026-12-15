from check import *
sys.path.insert(0,str(here/'adapter'))
from integrate import integrate
tree=Path(env['RUST_TREE'])
(work/'controls.lsrk').write_text(program())
run('native',laser,'build','controls.lsrk','--release','--lean','--static-lib','libcontrols.a','--emit-abi','abi',rung=1)
integrate(tree,work,run)
