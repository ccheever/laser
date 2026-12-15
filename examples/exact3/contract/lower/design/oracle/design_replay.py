def literal(s):
    return 'b"' + ''.join(chr(c) if 32<=c<127 and c not in (34,92) else f'\\x{c:02x}' for c in s.encode())+'"'

def test(row):
    tag,data=row.split(' ',1)
    if tag=='B':
        b,n,v=data.split()
        return [f'return cl_package_band_line(band: {b}, line: {n})=={v}']
    if tag=='L':
        n,v=data.split()
        return [f'return cl_theme_packages_band({n})==0x{int(v):016x}']
    if tag=='U':
        msg,v=data.split('\t')
        return ['var buf: FixedArray[u8,256]=fixed_new()',
                f'let n=cl_package_unband(message: {literal(msg)}, edit dst: buf.as_mut_slice().take_mut({len(msg.encode())}))',
                f'return n=={len(v.encode())} and buf.as_slice().eq_at(0,{literal(v)})']
    raise ValueError(row)

def replay(rows):
    bodies=[test(r) for r in rows]
    bodies.append(['var dst: FixedArray[u8,4]=fixed_new()',
                   'if cl_package_unband(message: b"abcde", edit dst: dst.as_mut_slice())!=CL_NONE: return false',
                   'return cl_package_unband(message: b"\\xff", edit dst: dst.as_mut_slice())==CL_NONE and dst[0]==0'])
    return ''.join(f'\npub fn test_cl_design_{i}() -> bool:\n  facets fuel\n  '+'\n  '.join(body)+'\n' for i,body in enumerate(bodies))
