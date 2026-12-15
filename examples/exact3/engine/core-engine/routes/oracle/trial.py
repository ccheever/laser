from check import *
import harvest
from adapter.install import install
modules=['covered','routing']
if P('oracle/adapter/dialog.rs').exists(): modules+=['dialogs']
install(rust,tree,abi,modules)
stage={}
for name,flags in [('portable',''),('native',harvest.native)]:
    if len(sys.argv)>1 and name!=sys.argv[1]: continue
    for target,args in [('scene',['--test','declarative_scene_1209']),('unit',['--lib','routing_tests::'])]:
        harvest.cargo(tree,'trial_'+name+'_'+target,['exact-core-engine',*args],stage,flags)
