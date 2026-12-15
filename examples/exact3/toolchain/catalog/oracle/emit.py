def lit(data):
    if isinstance(data,str):data=data.encode()
    return 'b"'+''.join(f'\\x{b:02x}' for b in data or [])+'"'

def val(v):
    if isinstance(v,(bool,int)):return str(v).lower()
    return lit(v)

def call(fn,names,values):
    assert len(names.split())==len(values)
    return fn+'('+','.join(name+': '+val(v) for name,v in zip(names.split(),values))+')'

def check_case(row):
    key,*args=row
    if key=='anchor':
        now,issued,trace,tag,floor=args
        return 'return '+call('xtc_test_anchor','now issued events tag floor',[now,issued,bytes(n for pair in trace for n in pair),tag,floor])
    if key=='withdraw':
        commits,v=args
        buf=bytearray()
        ends=bytearray(4)
        for c in commits:
            buf.extend(c.encode())
            ends.extend(len(buf).to_bytes(4,'little'))
        assert len(v)==len(commits)<67
        return 'return '+call('xtc_test_withdraw','data offsets result',[buf,ends,v])
    if key=='validity':
        a,b,w,now,e=args
        if e:assert e[0]=='toolchain.trust-refused' and e[2] is None
        return 'return '+call('xtc_test_validity','a b w check now expected',[a,b,w,now is not None,now or 0,e[1] if e else ''])
    if key in ('number','digest'):
        raw,result,e=args
        if e:assert e==['toolchain.trust-invalid','invalid '+('sequence' if key=='number' else 'pin'),None]
        fallback=97 if key=='number' else []
        return 'return '+call('xtc_test_'+key,'s ok expected',[raw,not e,fallback if e else result])
    assert key=='text'
    n,pages,more,d,c,t,rows,text=args
    prefix=call('xtc_catalog_title','count domain channel target seq pages more',[len(rows),d,c,t,n,pages,more])[:-1]
    body=['var dst: FixedArray[u8,640]=fixed_new()','let expected='+lit(text),'dst[expected.len]=233',
        'var p='+prefix+',edit dst: dst.as_mut_slice().take_mut(0))',
        'if p!='+prefix+',edit dst: dst.as_mut_slice()): return false']
    for i,(name,version,core,withdrawn) in enumerate(rows):
        params=[(n-i)%(2**64),withdrawn,name,version is not None,version,core]
        line=call('xtc_catalog_line','seq withdrawn commit present version core',params)[:-1]
        body+=['let size'+str(i)+'='+line+',edit dst: dst.as_mut_slice().take_mut(0))',
               'if size'+str(i)+'!='+line+',edit dst: dst.as_mut_slice().tail_mut(as_u32(p))): return false',
               'p+=size'+str(i)]
    body+=['return p==as_u64(expected.len) and dst[expected.len]==233 and dst.as_slice().eq_at(0,expected)']
    return '\n\t'.join(body)
