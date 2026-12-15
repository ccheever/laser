"""Install in a scratch source copy, preserving every suite and fixture."""
from pathlib import Path
import os,shutil
src=Path(os.environ['RUST_TREE'])/'contract/syntax/src'
dest=Path('work/contract/syntax/src')
shutil.copytree(src,dest,dirs_exist_ok=True)
here=Path(__file__).parent
for name in 'anatomy color_profile decorations keyframes theme states parts vnext_decls'.split():
    (dest/'parser'/f'{name}.rs').write_text('')
v=dest/'parser/view.rs'
v.write_text('pub(super) use super::bridge::heading_tag;\n')
code='\n'.join((here/f'{name}.rs').read_text() for name in ['bridge','members','view','expressions','trace','style','api'])
(dest/'parser/bridge.rs').write_text(code)
p=dest/'parser.rs'
field='    view_tokens: std::cell::OnceCell<(std::rc::Rc<Vec<u32>>,std::rc::Rc<Vec<u8>>,std::cell::Cell<bool>)>,'
p.write_text(p.read_text().replace("struct Parser<'src> {","struct Parser<'src> {\n"+field)+'\nmod bridge;\n')
p=dest/'parser/migration.rs'
p.write_text(p.read_text().replace('            source: "",','            view_tokens:Default::default(),\n            source: "",'))
with (dest/'parser/bridge.rs').open('a') as f:
    f.write('\n#[cfg(cs_view_audit)] mod audit {\n'+(here/'audit.rs').read_text()+'\n}\n')
    f.write('#[cfg(cs_view_audit)] pub use audit::{view_hits,view_skip};\n')
    f.write('#[cfg(cs_view_audit)] use audit::{skip_view,hit_view};\n')
with (dest/'parser.rs').open('a') as f:
    f.write('\n#[cfg(cs_view_audit)] pub use bridge::{view_hits,view_skip};\n')
    f.write('#[cfg(cs_view_audit)]\n'+(here.parent/'probes.rs').read_text())
with (dest/'lib.rs').open('a') as f:
    f.write('\n#[cfg(cs_view_audit)] pub use parser::{view_hits,view_skip,view_probes};\n')
