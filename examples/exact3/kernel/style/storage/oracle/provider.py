"""Supply the schema exports named by the style facade in the flat join."""
import runpy
from pathlib import Path
from focus import focus, decl
from schema import provider as schema


def providers(source):
    root = Path(__file__).resolve().parents[2]
    existing = {match[1] for match in decl.finditer(schema())}
    for owner in ('roles','effects','properties_text','lengths','rows'):
        provider = runpy.run_path(str(root/owner/'oracle/provider.py'))
        existing.update(match[1] for match in decl.finditer(provider['providers'](source)))
    units = source(['vendor/kernel/schema/'+name for name in
                    ('types','build/rows','node','bars','confirmation','detents','symbols')])
    marker = '\n// Schema facade imports\n'
    roots = """sc_bar sc_facts sc_rel_has sc_time_format sc_row_box sc_tree_flags sc_header
               sc_is_alert sc_alert_text sc_detent_word sc_detents sc_order sc_icon_rule
               sc_icon sc_icon_form sc_symbol"""
    selected = focus(units+marker,marker,roots)
    matches = list(decl.finditer(selected))
    return ''.join(selected[m.start():matches[i+1].start() if i+1<len(matches) else len(selected)]
                   for i,m in enumerate(matches) if m[1] not in existing)
