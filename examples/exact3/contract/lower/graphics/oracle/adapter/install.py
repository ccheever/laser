from pathlib import Path
import re,shutil

here=Path(__file__).resolve().parent
def install(lower):
    path=lower/'svg.rs'
    text=path.read_text()
    text=text[:text.index("/// SVG children after conditions")]+'''
#[path="svg/hoist.rs"]
mod hoist;
pub(crate) use hoist::{constant_children,hoist_conditional_svg};
'''
    for name,body in {
        'is_element':'cl_ffi::cl_svg_is_element(tag.as_bytes()).unwrap()',
        'is_length_prop':'cl_ffi::cl_svg_is_length_prop(attr.as_bytes()).unwrap()',
        'in_svg':'cl_ffi::cl_svg_in_svg(inside,parent_tag.unwrap_or("").as_bytes()).unwrap()',
    }.items():
        start=text.index('{',text.index('fn '+name+'('))
        text=text[:start+1]+'\n    '+body+text[text.index('\n}',start):]
    path.write_text(text)
    for name in ['hoist','tree']:
        shutil.copyfile(here/(name+'.rs'),lower/'svg'/('graphics_tree.rs' if name=='tree' else 'hoist.rs'))
    path=lower/'symbols.rs'
    text=path.read_text().replace('use contract_syntax::{Expr, Span, TemplatePart};',(here/'projection.rs').read_text())
    path.write_text(text)
    for name in ['ink','tint']:
        shutil.copyfile(here/(name+'.rs'),lower/'symbols'/(name+'.rs'))
