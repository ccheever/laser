import shutil,os,sys
from pathlib import Path
here=Path(__file__).parent
src=Path(os.environ["RUST_TREE"])/'contract/syntax/src'
def read(name):
    return (here/name).read_text()+'\n'
doc=read("adapter/document.rs")
bridge=read("adapter/bridge.rs")
if sys.argv[1]=='observe':
    path=Path('observed')
    shutil.copytree(src,path,dirs_exist_ok=True)
    f=path/'migrate/press.rs'
    s=f.read_text()
    target='let end = crate::parser::attribute_value_end'
    assert s.count(target)==1
    f.write_text(s.replace(target,'super::REQUESTS.with(|r|r.borrow_mut().push(first as u32));\n        '+target))
    with (path/'migrate.rs').open('a') as out:
        out.write(doc.replace('Node, Span, Token','Node, Token'))
        out.write(bridge[bridge.index('fn pack('):bridge.index('pub fn retired_edits')])
        out.write(read("observe.rs"))
    shutil.copy(here/'inputs.rs','inputs.rs')
else:
    path=Path('work/contract/syntax/src')
    shutil.copytree(src,path,dirs_exist_ok=True)
    (path/'migrate.rs').write_text(bridge)
    (path/'migrate/press.rs').write_text(doc+read("adapter/press.rs"))
