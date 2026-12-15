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
    path.write_text('\n'.join((here/f).read_text() for f in ['projection.rs','catalog.rs','symbols.rs']))
    for name in ['ink','tint']:
        shutil.copyfile(here/(name+'.rs'),lower/'symbols'/(name+'.rs'))
    svg=lower/'svg.rs'
    text=svg.read_text()
    def replace(start,stop,body):
        nonlocal text
        a=text.index(start)
        b=text.index(stop,a)
        text=text[:a]+body+'\n'+text[b:]
    replace('/// What an SVG container','/// SVG length attributes','')
    replace('pub(crate) fn svg_only_prop','/// A named refusal','pub(crate) fn svg_only_prop(attr:&str)->bool{cl_ffi::cl_svg_only_prop(attr.as_bytes()).unwrap()}')
    # The return type is a static borrow. Keep only the immutable strings.
    before=text[text.index('pub(crate) fn refused_tag'):text.index('impl Lowerer')]
    literals=re.findall(r'"(?:[^"\\]|\\.)*"',before,re.S)
    reasons=[x for x in literals if len(x)>35]
    assert len(reasons)==4
    replace('pub(crate) fn refused_tag','impl Lowerer',
        "pub(crate) fn refused_tag(tag:&str)->Option<&'static str>{let texts=["+','.join(reasons)+"];cl_ffi::cl_svg_refused_tag(tag.as_bytes()).unwrap().checked_sub(1).map(|id|texts[id as usize])}")
    replace('/// Refuse an invalid SVG structure','fn timeline_bound','')
    replace('fn check_length_text(', 'fn default_part(',(here/'lengths.rs').read_text())
    replace('    pub(crate) fn declare_keyframes(', '    pub(crate) fn compose_animation(', (here/'frames.rs').read_text())
    replace('pub(crate) fn animation_reason(', '#[path="svg/hoist.rs"]','')
    replace('fn check_length_text(', 'fn project(', '')
    replace('fn timeline_bound(', 'fn check_svg_attrs_with(', (here/'choices.rs').read_text()+(here/'literals.rs').read_text())
    replace('    pub(crate) fn compose_animation(', 'pub(crate) fn check_svg_with(', (here/'compose.rs').read_text())
    replace('fn default_part(', '#[path="svg/hoist.rs"]','')
    text=text.replace('use exact_motion::animation::LONGHANDS;', '').replace('use exact_motion::{Animation, Animations, Keyframes, Property};','use exact_motion::Property;')
    svg.write_text(text.replace('use std::cell::Cell;', ''))
