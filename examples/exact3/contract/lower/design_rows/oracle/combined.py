"""Supply the group's adapter and the assembled K library to the parent runner."""
from check import *
from groups import assemble
from overlay import overlay
from adapter.install import install

folder=work/'joined'
if folder.exists():
    shutil.rmtree(folder)
folder.mkdir()
body,paths=assemble()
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
subprocess.run(['python3','-B',str(stage/'oracle/adapter/run.py')],cwd=folder,check=True)
results=json.loads((folder/'integration.json').read_text())
summary=dict(initial,joined_files=len(paths),sha256=digest(source_text),
             lean=re.search(r'LEAN (\d+/\d+)',built)[1],
             command='./check.sh joined',checks={})
for name,r in results.items():
    calls=[f for f in r['bindings_called'] if f.startswith(('cl_control_roles','cl_rows_','cl_theme_inherit'))]
    summary['checks'][name]=dict(command=r['command'],passed=r['passed'],ignored=r['ignored'],bindings=calls)
require_unchanged(initial,'design rows joined')
(root/'joined.json').write_text(json.dumps(summary,indent=2)+'\n')
