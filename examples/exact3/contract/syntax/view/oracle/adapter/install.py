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
field='    view_tokens: std::cell::OnceCell<(std::rc::Rc<Vec<u32>>,std::rc::Rc<Vec<u8>>)>,'
p.write_text(p.read_text().replace("struct Parser<'src> {","struct Parser<'src> {\n"+field)+'\nmod bridge;\n')
p=dest/'parser/migration.rs'
p.write_text(p.read_text().replace('            source: "",','            view_tokens:Default::default(),\n            source: "",'))
