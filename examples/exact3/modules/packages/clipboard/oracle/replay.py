def literal(b):
    if isinstance(b,str): b=b.encode()
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else '\\x%02x'%x for x in b)+'"'

def case(op,args):
    if op=="html":
        text,clean,plain=args
        return f"""var link: FixedArray[u8, 4096]=fixed_new()
let size=clip_html(s: {literal(text)}, edit dst: buf.as_mut_slice(), edit link: link.as_mut_slice())
if size!={len(clean.encode())} or not buf.as_slice().eq_at(0, {literal(clean)}): return false
let count=clip_plain(s: {literal(clean)}, edit dst: buf.as_mut_slice())
return count=={len(plain.encode())} and buf.as_slice().eq_at(0, {literal(plain)})"""
    if op=="invalid":
        text,status=args
        return f"""var link: FixedArray[u8, 16]=fixed_new()
return clip_html(s: {literal(text)}, edit dst: buf.as_mut_slice(), edit link: link.as_mut_slice())=={status<<32}"""
    if op=="crc":
        v,expected=args
        return f'return clip_crc({literal(v)})=={expected}'
    if op=="png":
        v,st,detail,out=args
        r=(st<<32)+(detail if st else len(out))
        check=f'let r=clip_png(s: {literal(v)}, edit dst: buf.as_mut_slice())\nreturn r=={r}'
        if not st: check+=f' and buf.as_slice().eq_at(0, {literal(out)})'
        return check
    if op=="limit":
        n=args[0]
        return f'return clip_limit({n}) and not clip_limit({n+1})'
    if op=="schema":
        s=args[0]
        return f'return clip_schema(edit dst: buf.as_mut_slice())=={len(s)} and buf.as_slice().eq_at(0, {literal(s)})'
    if op=="identity":
        return '\n'.join(f'if clip_identity(write: {b}, edit dst: buf.as_mut_slice())!={len(s)} or not buf.as_slice().eq_at(0, {literal(s)}): return false' for b,s in zip(['false','true'],args))+'\nreturn true'
    raise ValueError(op)

def replay(rows):
    for i,(op,*args) in enumerate(rows):
        code=case(op,args)
        if 'buf.' in code: code='var buf: FixedArray[u8, 8192]=fixed_new()\n'+code
        yield f'pub fn test_clip_{op}_{i}() -> bool:\n  facets fuel\n  '+code.replace('\n','\n  ')+'\n'
