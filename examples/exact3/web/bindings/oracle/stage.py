from pathlib import Path
import os,shutil
work=Path(os.environ['TMPDIR'])
rust=Path(os.environ.get('RUST_TREE','.'))
tree=work/'reference'
def version_reference():
    body=(rust/'web/src/bindings.rs').read_text()
    tail=body.index('    let mut values: Vec<_> = values.into_iter().collect();',body.index('fn version_inputs('))
    return 'fn version_reference(values: BTreeSet<String>, router: bool) -> Result<VersionInputs, String> {\n'+body[tail:body.index('\n}',tail)+2]
def prepare():
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    src='web/src/bindings.rs'
    update(tree/src,(rust/src).read_text()+'\n#[cfg(test)]\n#[path="bindings_probe.rs"]\nmod bindings_probe;\n')
    update(tree/'web/src/bindings_probe.rs',Path('oracle/harvest.rs').read_text())
    src=tree/'web/src'
    adapter=Path('oracle/adapter/constants.rs').read_text()+'\n'+Path('oracle/adapter/plan.rs').read_text()
    oracle=version_reference()
    update(src/'bindings_versions.rs',oracle+'\n'+Path('oracle/versions.rs').read_text())
    update(src/'bindings_queries.rs','include!("bindings_versions.rs");\n'+'mod adapter_constants {\n'+adapter+'\n}\n'+Path('oracle/queries.rs').read_text()+'\n'+Path('oracle/adapter/plan.rs').read_text()+'\n'+Path('oracle/constants.rs').read_text()+'\n'+Path('oracle/generated.rs').read_text()+'\n'+Path('oracle/adapter/rows.rs').read_text()+'\n'+Path('oracle/rows.rs').read_text()+'\n'+Path('oracle/style.rs').read_text()+'\n'+Path('oracle/adapter/selection.rs').read_text()+'\n'+Path('oracle/selection.rs').read_text())
    update(src/'bindings_window.txt',(rust/'web/src/binding_length_tests.rs').read_text().split('r#"')[1].split('"#')[0])
    update(src/'binding-stops.rs',(rust/'web/src/binding-stops.rs').read_text()+'\n'+Path('oracle/proof.rs').read_text())
    for file,extra in [('binding-constants.rs','pub(super) fn probe_pure(f: Stdlib)->bool { pure(f) }'),('binding-members.rs','pub(super) fn probe_guard(p: &Plan,c: Code)->bool { simple_guard(p,c) }')]:
        if file=="binding-members.rs": extra+="\n"+Path("oracle/visits.rs").read_text()
        update(src/file,(rust/'web/src'/file).read_text()+'\n'+extra+'\n')
def update(path,text):
    if not path.exists() or path.read_text()!=text: path.write_text(text)
if __name__=='__main__':
    prepare()
