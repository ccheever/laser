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
install(overlay(input_tree,tree))
env['RUST_TREE']=str(input_tree)
# The expressions installer extracts PlanBuilder's body interner first.
# Collections accepts an existing collection_body. Alias the same method
# in the scratch Plan crate so only one installer extracts the Rust body.
builder=input_tree/'plan/src/builder.rs'
with builder.open('a') as out:
    out.write("""
impl PlanBuilder {
    /// Share the Plan interner between the two assembled K visitors.
    pub fn collection_body(&mut self, bytes: Vec<u8>) -> Code {
        self.expressions_body(bytes)
    }
}
""")
# A landed expressions template uses Default for the two empty maps.
# The styles installer looks for the pinned Rust spelling of that pair.
# Normalize the scratch template only. Both fields are replaced together.
stage=folder/'stage/lower'
shutil.copytree(parent,stage,symlinks=True)
template=stage/'expressions/oracle/adapter/eval.rs'
maps='styles: Default::default(),\n        omitted_styles: Default::default(),'
template.write_text(template.read_text().replace(maps,maps.replace('Default::default()', 'BTreeMap::new()')))
from join_report import record
# The checked function table returns the pair by value. Match its new
# call spelling when installing the collections K lookup.
services=stage/'collections/oracle/adapter/services.py'
lookup='self.fns.get(name).copied()'
services.write_text(services.read_text().replace(lookup,'self.fns.get(name)'))
# The parent still embeds an older params installer. Run the params
# group's current installer, keeping the parent's exact required.tsv
# call inventory and original test suffix checks.
params=stage/'oracle/adapter/params_projection.py'
script=params.read_text()
a=script.index('    replaced=[]')
b=script.index("    for name in ['motion','params','params/rewrite','scale','var_tokens']:")
params.write_text(script[:a]+"""    current=runpy.run_path(str(adapter/'run.py'))['install']
    registered,_=current(lower,tree,overlay)
    assert registered==required
"""+script[b:])
# The expressions adapter now lends a pair by value instead of a
# reference into a map. Project the shape expected by Graph::project
# from the checked K lookups, keeping its original lexical order.
functions=stage/'expressions/oracle/adapter/functions.rs'
with functions.open('a') as out:
    out.write("""
impl<'a> Functions<'a> {
    pub(crate) fn graph_pairs(&self) -> std::collections::BTreeMap<&'a str, (&'a contract_syntax::FnDecl, &'a Expr)> {
        self.declarations.iter().filter_map(|f| {
            self.get(&f.name).map(|pair|(f.name.as_str(),pair))
        }).collect()
    }
}
""")
for group,name,old,new in [
        ('sources','resource_args','&self.fns,','&self.fns.graph_pairs(),'),
        ('styles','state_route','fns.get(f).map(|(_,b)|*b)','fns.get(f).map(|(_,b)|b)'),
        ('values','style','self.fns.get(name).copied()','self.fns.get(name)')]:
    path=stage/group/'oracle/adapter'/(name+'.rs')
    path.write_text(path.read_text().replace(old,new))
# expressions.widen imports adapter.services relative to its own oracle.
# Expose the staged sibling in the child process only.
child=dict(env)
child['PYTHONPATH']=os.pathsep.join(filter(None,[str(stage/'expressions/oracle'),env.get('PYTHONPATH')]))
runner=subprocess.run(['python3','-B',str(stage/'oracle/adapter/run.py')],cwd=folder,env=child,
                      text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
print(runner.stdout,flush=True)
require_unchanged(initial,'design rows joined')
record(work,folder,initial,paths,built+'\n'+runner.stdout,runner.returncode)
sys.exit(runner.returncode)
