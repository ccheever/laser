from pathlib import Path
import os, shutil, subprocess, json
work=Path(os.environ['TMPDIR']).resolve()
root=Path(os.environ['RUST_TREE']).resolve()
tree=work/'reference'
regions=tree/'web/src/regions'
def prepare():
    if not (tree/'Cargo.toml').exists():
        shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    (tree/'target').mkdir(exist_ok=True)
    shutil.copyfile(root/'web/src/regions.rs',tree/'web/src/regions.rs')
    for f in ('data_split.rs','data_arms.rs','data_library.rs','eligibility.rs'):
        shutil.copyfile(root/'web/src/regions'/f,regions/f)
    for f in ('src/regions/data_split_tests.rs','tests/delivery-cold-scroll.rs'):
        assert (tree/'web'/f).read_bytes()==(root/'web'/f).read_bytes()

def view_import():
    path=Path(os.environ.get('WEB_PARENT','..')).resolve()/'shared/adapter/plan_view.rs'
    return '#[path = '+json.dumps(str(path))+'] mod split_view;\n'

def harvest():
    prepare()
    for file, additions in [('data_split',['publication','policies']),('data_library',['adapter/semantic','examples','adapter/initializers','initializers']),('data_arms',['adapter/selector','harvest'])]:
        with (regions/(file+'.rs')).open('a') as out:
            if file=='data_arms': out.write('\n'+view_import())
            for add in additions:
                out.write('\n'+Path('oracle/'+add+'.rs').read_text())
    split=regions/'data_split.rs'
    split.write_text(split.read_text().replace('fn boot(', 'pub(super) fn boot('))
    policies=work/'policies.json'
    initializers=work/'initializers.json'
    selectors=work/'selectors.json'
    examples=work/'examples.json'
    publications=work/'publications.json'
    arms=work/'arms.json'
    for path in [selectors,examples,publications,arms,initializers,policies]:
        path.unlink(missing_ok=True)
    cmd=['cargo','test','--offline','--locked','-p','exact-static-web','--lib','web_split_']
    with (work/'harvest-result.log').open('w') as out:
        subprocess.run(cmd,cwd=tree,stdout=out,stderr=subprocess.STDOUT,env=dict(os.environ,SPLIT_POLICIES=str(policies),SPLIT_INITIALIZERS=str(initializers),SPLIT_PUBLICATIONS=str(publications),SPLIT_ARMS=str(arms),SPLIT_SELECTORS=str(selectors),SPLIT_EXAMPLES=str(examples)),check=True)
    return json.loads(selectors.read_text()),json.loads(examples.read_text())+json.loads(arms.read_text())+json.loads(publications.read_text())+json.loads(initializers.read_text())+json.loads(policies.read_text())
if __name__=='__main__': harvest()
