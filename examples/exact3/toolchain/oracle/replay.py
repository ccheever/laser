import json
from pathlib import Path

def literal(b):
    return 'b"'+''.join(f'\\x{x:02x}' for x in b)+'"'

def replay(rows):
    out = []
    for i,(kind,path,data,err) in enumerate(rows):
        if err:
            code, reason, fix = err
            assert code=='toolchain.payload-invalid' and fix
            a,b = reason.encode(),fix.encode()
        else:
            a,b = b'',b''
        n=len(a)+len(b)
        out.append(f'''
pub fn test_xtc_{i}() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u8, {n+1}]=fixed_new()
	dst[{n}]=171
	let size=xtc_check(kind: {kind}, data: {literal(bytes.fromhex(data))}, path: {literal(path.encode())}, edit dst: dst.as_mut_slice().take_mut({n}))
	if size!={(len(b)<<32)+len(a)} or dst[{n}]!=171: return false
	return dst.as_slice().eq_at(0,{literal(a+b)})
''')
    return ''.join(out)
