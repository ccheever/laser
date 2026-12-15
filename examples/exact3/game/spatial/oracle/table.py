from pathlib import Path
import sys,os
src=Path(os.environ['RUST_TREE'])/'game/spatial/src'
dst=Path(sys.argv[1])
def part(name,fn):
    text=(src/(name+'.rs')).read_text()
    a=text.index('pub(crate) fn '+fn)
    return text[a:text.index('\n}',a)+2]+'\n'
(dst/'main.rs').write_text('''
mod index {pub type Key=[i32;3];}
#[derive(Clone,Copy)] enum Seed{ProbeEveryCell,Remembers,Revived,Unmasked}
mod members;
mod cells;
mod search {use super::index::Key;
'''+part('search','volume')+part('search','inside')+'}\nmod shape {\n'+part('shape','axes')+'}\nfn main(){cells::trace()}\n')
(dst/'members.rs').write_bytes((src/'members.rs').read_bytes())
(dst/'cells.rs').write_bytes((src/'cells.rs').read_bytes()+Path('oracle/table.rs').read_bytes())
