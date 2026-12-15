"""Install in a scratch source copy, preserving every suite and fixture."""
from pathlib import Path
import os,shutil,re
src=Path(os.environ['RUST_TREE'])/'contract/syntax/src'
dest=Path('work/contract/syntax/src')
shutil.copytree(src,dest,dirs_exist_ok=True)
here=Path(__file__).parent
for name in 'anatomy color_profile decorations keyframes theme states parts'.split():
    (dest/'parser'/f'{name}.rs').write_text('')
v=dest/'parser/view.rs'
v.write_text('pub(super) use super::bridge::heading_tag;\n')
code='\n'.join((here/f'{name}.rs').read_text() for name in ['bridge','members','view','expressions'])
v=dest/'parser/vnext_decls.rs'
source=v.read_text()
for method in ['parse_fn_if_expr','looks_like_assert_scenario','parse_assert_scenario','expr_for_assert','parse_preview_provide']+re.findall(r'pub\(super\) fn (parse_\w+)',code):
    start=source.index(' fn '+method+'(')
    start=source.rindex('\n',0,start)+1
    end=source.index('\n    }',start)+6
    source=source[:start]+source[end:]
v.write_text(re.sub(r'^    ///.*\n','',source,flags=re.M))
(dest/'parser/bridge.rs').write_text(code)
p=dest/'parser.rs'
field='    view_tokens: std::cell::OnceCell<(std::rc::Rc<Vec<u32>>,std::rc::Rc<Vec<u8>>)>,'
p.write_text(p.read_text().replace("struct Parser<'src> {","struct Parser<'src> {\n"+field)+'\nmod bridge;\n')
p=dest/'parser/migration.rs'
p.write_text(p.read_text().replace('            source: "",','            view_tokens:Default::default(),\n            source: "",'))
