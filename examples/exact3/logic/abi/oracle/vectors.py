def literal(b):
    return 'b"'+''.join(f'\\x{x:02x}' for x in b)+'"'

def header_tests(lines):
    k = ['pub fn test_labi_header() -> bool:', '\tfacets no_gc, fuel', '\tvar buf: FixedArray[u8, 265]=fixed_new()']
    for line in lines:
        op,data,want=line.split()
        inp=literal(bytes.fromhex(data.replace('-','')))
        exp=literal(bytes.fromhex(want))
        k.append(f'\tif labi_simple(op: {op}, data: {inp}, edit dst: buf.as_mut_slice())!={len(want)//2}: return false')
        k.append(f'\tif true:\n\t\tif not buf.as_slice().eq_at(0, {exp}): return false')
    return '\n'.join(k+['\treturn true',''])


def diagnostic_tests():
    from pathlib import Path
    k = ['pub fn test_labi_reasons() -> bool:', '\tfacets no_gc, fuel', '\tvar buf: FixedArray[u8, 256]=fixed_new()']
    for line in Path('oracle/errors.tsv').read_text().splitlines():
        code, reason = line.split('\t')
        b=(reason + (' ' if int(code) in [31,32,37,48] else '')).encode()
        k.append(f'\tif labi_message(code: {code}, edit dst: buf.as_mut_slice())!={len(b)}: return false')
        k.append(f'\tif true:\n\t\tif not buf.as_slice().eq_at(0, {literal(b)}): return false')
    return '\n'.join(k+['\treturn true',''])
