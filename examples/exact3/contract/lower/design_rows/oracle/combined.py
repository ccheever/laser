"""Supply the group's adapter and the assembled K library to the parent runner."""
from check import *
from groups import assemble
from overlay import overlay
from adapter.install import install

folder=work/'joined'
if folder.exists():
    shutil.rmtree(folder)
folder.mkdir()
try:
    body,paths=assemble()
except ValueError as error:
    failure=str(error).replace(str(parent)+'/', '')
    report=dict(initial,command='./check.sh joined',parent_exit=1,failure=failure,checks={})
    (work/'joined.json').write_text(json.dumps(report,indent=2)+'\n')
    raise
# Collections publishes the missing Plan imports and the separate
# kernel-style sibling through its own parent join helper.
import runpy
link=runpy.run_path(str(parent/'collections/oracle/linked.py'))['parent']
# Give the params group's two private functions distinct local names
# before the collections sibling imports its public equivalents.
for path in ('params/vendor/kernel_flat.lsrk','params/kernel.lsrk'):
    raw=joined(parent/path).expandtabs(2)
    assert body.count(raw)==1
    unique=re.sub(r'\bks_scale_(column|evaluate)\(',r'cl_dr_params_scale_\1(',raw)
    body=body.replace(raw,unique)
body=link(body,folder)
paths.extend(p for p in ('collections/vendor/kernel/style/api.lsrk','vendor/plan/shared/tables.lsrk') if p not in paths)
# The assets group's separate manifest contains the four exported
# Plan writers used by its Rust adapters.
assets=parent/'assets'
bridges=(assets/'builder.txt').read_text().split()
extra=runpy.run_path(str(assets/'oracle/plan.py'))['plan_sources'](assets,body,bridges)
body+='\n'+extra
for name in bridges:
    if 'assets/'+name not in paths:
        body+='\n'+joined(assets/name).expandtabs(2)
        paths.append('assets/'+name)
source_text=import_records(body)
(folder/'combined.lsrk').write_text(source_text)
shutil.copyfile(parent/'types.lsrk',folder/'types.lsrk')
built=run(laser,'build','combined.lsrk','--release','--lean','--static-lib',
          'libcombined.a','--emit-abi','combined_abi',cwd=folder)
print(built,flush=True)
input_tree=folder/'input'
lower=overlay(input_tree,tree)
install(lower)
env['RUST_TREE']=str(input_tree)
# The current parent installer owns the expression, collection, params
# and graph loans. Use its unmodified test and call gates.
from join_report import record
runner=subprocess.run(['python3','-B',str(parent/'oracle/adapter/run.py')],cwd=folder,env=env,
                      text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
print(runner.stdout,flush=True)
require_unchanged(initial,'design rows joined')
record(work,folder,initial,paths,built+'\n'+runner.stdout,runner.returncode)
sys.exit(runner.returncode)
