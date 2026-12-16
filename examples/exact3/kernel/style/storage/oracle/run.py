"""Generate K test entries from the checked-in stock results."""
import json
import os
import sys
from pathlib import Path

here = Path(__file__).resolve().parent
root = here.parents[1]
sys.path.insert(0,str(root/'oracle'))


def code():
    viewport=(root/'style_viewport.lsrk').read_text()
    start=viewport.index('@export_abi\nfn ks_viewport_unit_basis')
    base=viewport[start:viewport.index('fn ks_viewport_suffix')]
    import re
    types=(root/'types.lsrk').read_text()
    row=re.search(r"pub record KsRowValue:\n(?:\t.*\n)+",types)[0]
    modules='\n'.join((here.parent/name).read_text() for name in
                      (here.parent/'SOURCES.txt').read_text().splitlines())
    return row+base+re.sub('^from .* import .*$', '', modules, flags=re.M)


def literal(data):
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'


def focused():
    rows=[]
    for line in (here/'vectors.txt').read_text().splitlines():
        key,payload=line.split()
        if key=='project':
            rows.append(bytes.fromhex(payload))
        if key=='fields': fields=bytes.fromhex(payload)
        if key=='numbers': numbers=bytes.fromhex(payload)
        if key=='rules':
            rules=bytes.fromhex(payload)
    text=f'const KS_ST_RULES: Slice[u8]={literal(rules)}\n'+(here/'replay.lsrk').read_text()
    text+=f'\nconst KS_ST_FIELDS: Slice[u8]={literal(fields)}\nconst KS_ST_NUMBERS: Slice[u8]={literal(numbers)}\n'
    for i in range(0,len(rows),20):
        data=literal(b''.join(rows[i:i+20]))
        text+=f'\n@export_abi\nfn test_ks_storage_project_{i}() -> bool:\n\treturn ks_st_project({data})\n'
    return text


def tests():
    # The lead's cases.update() uses "storage" for the generator too.
    # Preserve that fixture when merging this group's tests into the join.
    from schema import generator_vectors
    data=[bytes.fromhex(s.split()[1]) for s in (root/'oracle/schema_vectors.txt').read_text().splitlines()
          if s.startswith('storage ')]
    assert data
    return generator_vectors('storage',data)+'\n'+focused()


if __name__=='__main__':
    dest=Path(os.environ.get('KMUTATE_ROOT',os.environ['CARGO_TARGET_DIR']))/'storage_probe.lsrk'
    dest.write_text(code()+focused())
    os.execv(os.environ['LASER'],[os.environ['LASER'],'test',str(dest),'--json'])
