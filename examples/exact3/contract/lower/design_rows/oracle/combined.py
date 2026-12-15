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
    (root/'joined.json').write_text(json.dumps(report,indent=2)+'\n')
    raise
source_text=import_records(body)
(folder/'combined.lsrk').write_text(source_text)
shutil.copyfile(parent/'types.lsrk',folder/'types.lsrk')
built=run(laser,'build','combined.lsrk','--release','--lean','--static-lib',
          'libcombined.a','--emit-abi','combined_abi',cwd=folder)
print(built,flush=True)
input_tree=folder/'input'
install(overlay(input_tree,tree))
env['RUST_TREE']=str(input_tree)
# A landed expressions template uses Default for the two empty maps.
# The styles installer looks for the pinned Rust spelling of that pair.
# Normalize the scratch template only. Both fields are replaced together.
stage=folder/'stage/lower'
shutil.copytree(parent,stage,symlinks=True)
template=stage/'expressions/oracle/adapter/eval.rs'
maps='styles: Default::default(),\n        omitted_styles: Default::default(),'
template.write_text(template.read_text().replace(maps,maps.replace('Default::default()', 'BTreeMap::new()')))
from join_report import record
runner=subprocess.run(['python3','-B',str(stage/'oracle/adapter/run.py')],cwd=folder,
                      text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
print(runner.stdout,flush=True)
require_unchanged(initial,'design rows joined')
record(root,folder,initial,paths,built+'\n'+runner.stdout,runner.returncode)
sys.exit(runner.returncode)
