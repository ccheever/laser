"""Join the full local library and its reachable vendor definitions."""
from pathlib import Path
import re

external = set("""
base_encode64 gr_search gr_search_at gr_answer gr_refusal
idp_index idp_size idp_validate idp_pick idp_rasterize_geometry_id
""".split())

def joined(extra=()):
    src = '\n'.join(Path(f).read_text() for f in Path("modules").read_text().split())
    # fields precedes number in the native and Wasm join.
    src = src.replace('from "fields.lsrk" import base_Decimal, base_Width', '')
    src = src.replace('pub record ', 'record ')
    result = {}
    roots = set(external).union(extra)
    # Keep export markers on their definitions during selection.
    pieces = re.split(r'(?m)(?=^(?:@export_abi )?(?:pub )?(?:fn|record|sum|const) \w+)', src.replace('@export_abi\n','@export_abi '))
    for piece in pieces:
        m = re.match(r'(?:@export_abi )?(?:pub )?(?:fn|record|sum|const) (\w+)', piece)
        if not m:
            continue
        name = m[1]
        assert name not in result, name
        result[name] = piece.replace('@export_abi ','@export_abi\n')
        if name.startswith(('pt_', 'PT_', 'Pt')):
            roots.add(name)
    assert external <= result.keys()
    active = set()
    while roots:
        name = roots.pop()
        if name not in active:
            active.add(name)
            roots.update(set(re.findall(r'\b\w+\b',result[name])) & result.keys() - active)
    return ''.join(v for k,v in result.items() if k in active)
