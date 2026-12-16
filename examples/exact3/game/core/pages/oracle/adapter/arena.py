"""Supply only the Rust bindings omitted for LaserArena* by the native generator.

A bounded view borrows a Rust-owned initialized slice. No C allocation
escapes, and the runtime cannot grow past the slice's length. The actual
reserve, row access, search and edit functions all come from shared K.
"""
from pathlib import Path
import re

def generate(root):
    header=(root/'pages.h').read_text()
    c=['''#include "pages.h"
typedef struct { GcBoundRow *ptr; uint32_t len; } RowLoan;
''']
    rust=[]
    for name,args in re.findall(r'^uint32_t laser_(gc_\w+)\((.*LaserArena.*)\);',header,re.M):
        params=[]; ffi=[]; actual=[]; types=[]; call=[]
        for arg in args.split(', '):
            typ,var=re.fullmatch(r'(.+?[ *])(\w+)',arg).groups()
            typ=typ.strip()
            if var=='out_ret':
                ret=typ.rstrip(' *')
                if ret=='uint32_t': ret='u32'
                continue
            params.append(arg.replace('LaserArena *','RowLoan'))
            actual.append('&arena' if var=='rows' else var)
            if var=='rows':
                t='&mut [GcBoundRow]'; raw='LaserMutSlice<GcBoundRow>'
                val='LaserMutSlice { ptr: rows.as_mut_ptr(), len: rows.len().try_into().unwrap() }'
            elif typ.startswith('Laser'):
                edit='Mut' in typ
                word=typ[-3:].lower()
                t=('&mut ' if edit else '&')+'['+word+']'
                raw=typ[:-3]+'<'+word+'>'
                val=typ[:-3]+' { ptr: '+var+('.as_mut_ptr()' if edit else '.as_ptr()')+', len: '+var+'.len().try_into().unwrap() }'
            elif typ.endswith('*'):
                base=typ.removeprefix('const ').rstrip(' *')
                raw=('*const ' if typ.startswith('const ') else '*mut ')+base
                t=('&' if typ.startswith('const ') else '&mut ')+base
                val=var
            else:
                t=raw={'uint32_t':'u32','uint64_t':'u64'}.get(typ,typ)
                val=var
            ffi.append(var+': '+raw); types.append(var+': '+t); call.append(val)
        if name=='gc_bound_reserve':
            params.append('uint32_t initialized')
            types.append('initialized: u32'); ffi.append('initialized: u32'); call.append('initialized')
            initial='initialized'
        else:
            initial='rows.len'
        c.append(f'''uint32_t bridge_{name}({", ".join(params)}, {arg}) {{
    if (!rows.len || rows.len > INT32_MAX{' || initialized > rows.len' if initial=='initialized' else ''}) return 4;
    LaserArena arena;
    LaserLayoutDesc type = {{sizeof(GcBoundRow), _Alignof(GcBoundRow), NULL}};
    laser_arena_init(&arena, type, (size_t)rows.len * sizeof(GcBoundRow));
    arena.data = (uint8_t *)rows.ptr;
    arena.cap = rows.len;
    arena.len = {initial};
    return laser_{name}({", ".join(actual)}, out_ret);
}}
''')
        rust.append(f'''extern "C" {{ fn bridge_{name}({", ".join(ffi)}, result: *mut {ret}) -> u32; }}
pub fn {name}({", ".join(types)}) -> Result<{ret}, LaserError> {{
    let mut out_ret = {ret}::default();
    let st = unsafe {{ bridge_{name}({", ".join(call)}, &mut out_ret) }};
    LaserError::from_status(st)?;
    Ok(out_ret)
}}
''')
    assert len(rust)==9,len(rust)
    (root/'bridge.c').write_text(''.join(c))
    return ''.join(rust)

if __name__=='__main__':
    root=Path('abi')
    (root/'bridge.rs').write_text(generate(root))
