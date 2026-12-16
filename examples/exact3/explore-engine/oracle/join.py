"""Use the same graph for Lean, replay, Wasm and mutation sampling."""
from pathlib import Path
import re

def source():
    pieces = [Path(f).read_text() for f in Path('oracle/order').read_text().splitlines()]
    # Only the private writer helpers are needed from these larger providers.
    for module, helpers in [('plan/values/num_writer', ['num_byte','num_char']),
                            ('kernel/style/position_try', ['ks_append'])]:
        body=Path('vendor',module+'.lsrk').read_text()
        for helper in helpers:
            pieces.append(re.search(r'(?m)^fn '+helper+r'\([^\n]+\n(?:\t[^\n]+\n)+', body)[0])
    # The generated root imports the single definition used by all consumers.
    imports=sorted(set(re.findall(r'(?m)^from "fields.lsrk" import (Ee\w+)$','\n'.join(pieces))))
    assert imports
    header=''.join('from "fields.lsrk" import '+name+'\n' for name in imports)
    return header+'\n'.join(re.sub(r'(?m)^from "[^"]+" import [^\n]+','',p) for p in pieces)

def guards(name=None):
    files=Path('oracle/guards').glob('*.lsrk' if name is None else name+'.lsrk')
    return ''.join(p.read_text() for p in sorted(files))

def cases():
    return ''.join(Path('oracle',p).read_text() for p in
                   ['private.lsrk','misuse.lsrk','edges.lsrk','vectors.txt','internal.txt'])+guards()

def audit(text):
    """Inspect the actual joined input before handing it to Laser."""
    from collections import Counter
    names=Counter(re.findall(r'(?m)^(?:pub )?(?:fn|record|sum|const|owner) +(\w+)',text))
    duplicates=[k for k,n in names.items() if n!=1]
    assert not duplicates,duplicates
    # Ignore strings and comments so embedded contract sources never count.
    code=re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*',lambda m:'BYTE_LITERAL' if m[0][0]=='b' else '',text)
    needles=re.findall(r'\.eq_at\([^,]+,\s*([^)]*)\)',code)
    assert all(k=='BYTE_LITERAL' for k in needles),needles
    assert not re.search(r'Slice\[i64\]|arena_new\(',code)
    widths={'EeEffect':16,'u8':1,'u32':4,'i32':4,'u64':8,'i64':8,'f32':4,'f64':8}
    sizes=[sum(widths[t]*int(n) for t,n in re.findall(r'FixedArray\[(\w+),\s*(\d+)\]',fn))
           for fn in re.split(r'(?m)^(?:pub )?fn ',code)]
    assert max(sizes)<1048576
    return dict(declarations=len(names),literal_needles=len(needles),
                max_local_arrays_bytes=max(sizes),wasm_stack_bytes=4194304)
