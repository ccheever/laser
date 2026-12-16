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
# The standalone expressions service has its own module outside
# sources.txt. Include it once for the real visit and function calls.
visits='expressions/visits.lsrk'
if visits not in paths:
    body+='\n'+joined(parent/visits)
    paths.append(visits)
source_text=import_records(body)
(folder/'combined.lsrk').write_text(source_text)
shutil.copyfile(parent/'types.lsrk',folder/'types.lsrk')
built=run(laser,'build','combined.lsrk','--release','--lean','--static-lib',
          'libcombined.a','--emit-abi','combined_abi',cwd=folder)
print(built,flush=True)
input_tree=folder/'input'
lower=overlay(input_tree,tree)
install(lower)
# The parent currently stages the asset adapters without their
# document projection. Use the same module as assets/oracle/integrate.py.
if 'asset_document' not in (parent/'oracle/adapter/group_projections.py').read_text():
    shutil.copyfile(parent/'assets/oracle/document.rs',lower/'asset_document.rs')
    with (lower/'lib.rs').open('a') as lib:
        lib.write('\nmod asset_document;\n')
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
