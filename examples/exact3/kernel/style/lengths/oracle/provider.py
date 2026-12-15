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
    for name in ('roles','effects','properties_text'):
        supplied=runpy.run_path(str(here/name/'oracle/provider.py'))['providers'](source)
        seen.update(m[1] for m in decl.finditer(supplied))
    units=source([base+'fields',base+'number']+[path+x for x in
        ['types','build/rows','metrics']])
    mark='\n// length dependencies\n'
    text=focus(units+mark,mark,'sc_named sc_length_in sc_number_in sc_text_style_size sc_text_style_weight sc_column_index sc_ramp sc_row sc_nat sc_bool')
    matches=list(decl.finditer(text))
    return ''.join(text[m.start():matches[i+1].start() if i+1<len(matches) else len(text)]
                   for i,m in enumerate(matches) if m[1] not in seen)
