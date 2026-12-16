from focus import focus,decl
from pathlib import Path
import runpy

def providers(source):
    base='vendor/base/snapshot/007/'
    path='vendor/kernel/schema/'
    here=Path(__file__).resolve().parents[2]
    # Roles supplies the shared image and effects supplies the decimal
    # reader. Do not emit those declarations twice in the flat build.
    from schema import provider as schema
    seen=set(m[1] for m in decl.finditer(schema()))
    for name in ('roles','effects'):
        supplied=runpy.run_path(str(here/name/'oracle/provider.py'))['providers'](source)
        seen.update(m[1] for m in decl.finditer(supplied))
    units=source([base+'fields',base+'number']+[path+x for x in
        ['types','build/rows','enums','fonts','control','text','metrics']])
    mark='\n// property providers\n'
    text=focus(units+mark,mark,'sc_physical sc_length_in sc_control sc_css sc_axes sc_mandatory sc_along sc_pinch sc_pans sc_font_error sc_font_parse sc_font_css sc_font_get sc_from_axes sc_ascent sc_trimmed')
    matches=list(decl.finditer(text))
    return ''.join(text[m.start():matches[i+1].start() if i+1<len(matches) else len(text)]
                   for i,m in enumerate(matches) if m[1] not in seen)
