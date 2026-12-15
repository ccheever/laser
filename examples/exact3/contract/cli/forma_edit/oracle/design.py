"""Stage the Forma parser and design-history provider in a separate archive."""
from stage import *
import re
exports={'forma_lines','forma_parse','forma_history_edits','forma_history_order'}
def closure(root):
    defs={}
    for name in ['types.lsrk','core/*.lsrk','color/index.lsrk','check/*.lsrk','transactions/*.lsrk','edit/*.lsrk','folding/*.lsrk','values/*.lsrk','themes/*.lsrk','vendor/base/text.lsrk','vendor/base/number.lsrk']:
        for path in sorted(root.glob(name)):
            data=path.read_text()
            heads=list(re.finditer(r'(?m)^(?:pub )?(?:fn|record|const|sum|owner) (\w+)',data))
            for i,m in enumerate(heads):
                end=heads[i+1].start() if i+1<len(heads) else len(data)
                body=data[m.start():end]
                body=re.split(r'(?m)^(?:@|from |//)',body)[0].strip()
                if m[1] in defs:raise RuntimeError(m[1])
                defs[m[1]]=path,body
    needed=set(exports)
    pending=sorted(exports)
    while pending:
        word=pending.pop()
        path,body=defs[word]
        code=re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*','',body)
        for other in re.findall(r'\b(?:[Ff]orma\w*|FORMA_\w+|[Bb]ase\w*|BASE_\w+)\b',code):
            if other in defs and other not in needed:
                needed.add(other)
                pending.append(other)
    return [(path,('@export_abi\n'+body if name in exports else body.replace('pub fn ','fn ',1))) for name,(path,body) in defs.items() if name in needed]
def build():
    root=here.parent/'vendor/forma'
    snapshot=sorted((here.parent/'../../../base/snapshot').resolve().iterdir())[-1]
    for path in (root/'vendor/base').glob('*.lsrk'):
        assert path.read_bytes()==(snapshot/path.name).read_bytes(),path
    parts=closure(root)
    source='\n\n'.join(body for path,body in parts)+'\n'
    (work/'fe_design.lsrk').write_text(source)
    return [os.environ['LASER'],'build','fe_design.lsrk','--lean','--release','--emit-abi','design-abi','--static-lib','libfe_design.a']
if __name__=='__main__':
    import sys
    if '--vendor' in sys.argv:
        root=Path('../../../forma')
        files=set(path for path,_ in closure(root))
        for path in sorted(files):
            target=Path('vendor/forma')/path.relative_to(root)
            print(target)
            target.parent.mkdir(exist_ok=True,parents=True)
            shutil.copy(path,target)
    subprocess.run(build(),cwd=work,check=True)

def sweep(records):
    import artifacts
    shutil.copy(here/'design_sweep.rs',work)
    shutil.copy(here/'adapter/design.rs',work/'design_adapter.rs')
    shutil.copy(work/'design-abi/fe_design.rs',work/'design_binding.rs')
    args=artifacts.rustc('design_sweep',records,['exact_forma'])+['-l','static=fe_design']
    subprocess.run(args,cwd=work,check=True)
    result=subprocess.check_output(['./design_sweep'],cwd=work,text=True)
    print(result,flush=True)
    accepted,refused,edits,reverts=map(int,result.split())
    assert accepted+refused==1_000_000 and min(accepted,refused,edits,reverts)>0
    return dict(seed='2ca9351d',accepted=accepted,refused=refused,edits=edits,reverts=reverts)

def attach():
    """Link the vendored design provider for all design reads in scope."""
    import hashlib
    shutil.copy(work/'design-abi/fe_design.rs',src/'fe_design.rs')
    shutil.copy(here/'adapter/design.rs',src/'fe_versions.rs')
    digest=hashlib.sha256((work/'libfe_design.a').read_bytes()).hexdigest()
    with (src/'main.rs').open('a') as f:f.write('\nmod fe_design;\nmod fe_versions;\n// '+digest+'\n')
    p=src.parent/'build.rs'
    p.write_text(p.read_text().replace('fn main(){','fn main(){println!("cargo:rustc-link-lib=static=fe_design");'))
    for name in ('ops','contract','history'):
        p=src/('forma_'+name+'.rs')
        s=p.read_text()
        assert 'exact_forma::parse(' in s
        p.write_text(s.replace('exact_forma::parse(', 'crate::fe_versions::parse(')
            .replace('history::edits(', 'crate::fe_versions::edits(')
            .replace('history::revert(', 'crate::fe_versions::revert('))
