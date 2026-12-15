# Generates test_labi_encode_text_fields in edges.lsrk (paste its output there).
# Emit K tests: each descriptor encodes with every text field valid ("a"),
# and is refused with 57 when exactly one text field points at 0xff.
A='A'; X='X'; N='N'  # valid span, invalid-UTF-8 span, absent
cases=[
 # (comment, mode, fields, indexes of text fields to corrupt, raw indexes that accept X)
 ('encode.lsrk:14 outcome failure message', 8, [1,0,A], [2], []),
 ('encode.lsrk:29-36 outcome text message', 8, [5,0,A,A,A,0,A], [2,3,4,6], []),
 ('encode.lsrk:34 outcome binary message data is raw', 8, [5,1,A,A,A,0,A], [2,3,6], [4]),
 ('encode.lsrk:43 outcome surface name', 8, [7,0,A,0], [2], []),
 ('encode.lsrk:49 call source', 0, [0,A,A,0,0,0,0,0,0], [1], []),
 ('encode.lsrk:109,116 effects write name; value bytes are raw', 4, [0,0,0,1,A,A,0,0,N,N,0,A], [4], [5]),
 ('encode.lsrk:152 effects locked name', 4, [0,0,0,0,0,N,A], [6], []),
 ('encode.lsrk:158-168 overlay source, mutation and write source', 9, [A,A,A,1,9,A,A,A,N,0], [0,5,6], []),
 ('encode.lsrk:185 draw surface', 1, [7,0,1,A,A,0,0,0,0,0,0,0,0,0,0,0,0], [3], []),
 ('encode.lsrk:223 draw reply message', 6, [0,0,0,A], [3], []),
 ('encode.lsrk:243-244 metadata app and grants', 2, [A,A], [0,1], []),
 ('encode.lsrk:257 overlay refusal text', 5, [2,A], [1], []),
 ('encode.lsrk:228 raw bytes mode', 12, [A], [], [0]),
]
def lit(v):
    return {'A':'labi_span(start: 0,size: 1)','X':'labi_span(start: 1,size: 1)','N':'LABI_ABSENT'}.get(v,str(v)) if isinstance(v,str) else str(v)
out=['','// Host-contract checks on text spans the adapter lends to labi_encode.',
     '// Rust supplies these fields as String or &str and its decoder reads',
     '// them as text, so a span that is not UTF-8 is refused with 57, and',
     '// the same descriptor with valid text encodes. Raw fields accept 0xff.',
     'fn labi_utf8_case(mode: u32, f: Slice[u64]) -> u64:',
     '\tfacets no_gc, fuel',
     '\tvar dst: FixedArray[u8, 64]=fixed_new()',
     '\treturn labi_encode(mode:,f:,b: b"a\\xff",edit dst: dst.as_mut_slice())>>32',
     '',
     'pub fn test_labi_encode_text_fields() -> u32:',
     '\tfacets no_gc, fuel']
n=0
for comment,mode,fields,texts,raws in cases:
    n+=1
    size=len(fields)
    out.append(f'\t// {comment}')
    out.append(f'\tvar f{n}: FixedArray[u64, {size}]=fixed_new()')
    def assign(vals):
        for i,v in enumerate(vals): out.append(f'\tf{n}[{i}]={lit(v)}')
    assign(fields)
    code=n*100
    out.append(f'\tif labi_utf8_case(mode: {mode},f: f{n}.as_slice())!=0: return {code}')
    for k in texts+raws:
        code+=1
        out.append(f'\tf{n}[{k}]={lit(X)}')
        want=57 if k in texts else 0
        out.append(f'\tif labi_utf8_case(mode: {mode},f: f{n}.as_slice())!={want}: return {code}')
        out.append(f'\tf{n}[{k}]={lit(fields[k])}')
out.append('\treturn 0')
print('\n'.join(out))

# Second part: labi_later descriptors (encode mode 7, answer kind 1).
B='b"a\\xffGEThttps://ximage/jpegdefault"'
SP={'A':'labi_span(start: 0,size: 1)','X':'labi_span(start: 1,size: 1)','GET':'labi_span(start: 2,size: 3)',
    'URL':'labi_span(start: 5,size: 9)','JPG':'labi_span(start: 14,size: 10)','DEF':'labi_span(start: 24,size: 7)',
    'E':'labi_span(start: 0,size: 0)','N':'LABI_ABSENT','OUT':'labi_span(start: 40,size: 1)'}
names=['limit','continuation','storage','surface','name','payload','media','quality','alpha','grants','method','url','body','stream','socket','bytes','upload','cursor','origin','same','timeout','idle','from_file','to_file','redirect','cache','preload','prefetch','held','listen']
def later(**kw):
    d=dict(limit='N',continuation=0,storage='N',surface=0,name='N',payload='N',media='N',quality=0,alpha=0,grants='N',method='GET',url='URL',body='E',stream=0,socket=0,bytes=0,upload=0,cursor='N',origin='N',same=0,timeout=0,idle=0,from_file=0,to_file=0,redirect=0,cache='N',preload='N',prefetch=0,held=0,listen=0)
    tail=kw.pop('tail',[0])
    d.update(kw)
    return [1]+[d[n] for n in names]+tail
def capture(s,**k):
    return later(**{**dict(surface=s,name='A',payload='A',media='JPG',url='E'),**k})
poll=dict(limit=64,stream=1,cursor='A',origin='A',tail=[0,0])
# (comment, fields, expected error, expected first byte or None, exact result or None)
later_cases=[
 ('write.lsrk:297 ordered request', later(), 0, 1, None),
 ('write.lsrk:157 grant scope', later(grants='X'), 57, None, None),
 ('write.lsrk:297 method', later(method='X'), 57, None, None),
 ('write.lsrk:298 url', later(url='X'), 57, None, None),
 ('write.lsrk:173 header name', later(tail=[1,'X','A']), 57, None, None),
 ('write.lsrk:175 header value', later(tail=[1,'A','X']), 57, None, None),
 ('write.lsrk:285 cache mode', later(cache='X'), 57, None, None),
 ('write.lsrk:285 valid cache mode', later(cache='DEF'), 0, 12, None),
 ('write.lsrk:282 preload grammar refuses before writing', later(preload='X'), 0, 4, None),
 ('write.lsrk:304 long poll', later(**poll), 0, 10, None),
 ('write.lsrk:304 poll cursor grammar refuses', later(**{**poll,'cursor':'X'}), 0, 4, None),
 ('write.lsrk:305 poll origin grammar refuses', later(**{**poll,'origin':'X'}), 0, 4, None),
 ('write.lsrk:255 surface capture', capture(1), 0, 7, None),
 ('write.lsrk:255 surface name', capture(1,name='X'), 57, None, None),
 ('write.lsrk:258 surface restore', capture(2), 0, 8, None),
 ('write.lsrk:258 restore name', capture(2,name='X'), 57, None, None),
 ('write.lsrk:259 restore payload is raw', capture(2,payload='X'), 0, 8, None),
 ('write.lsrk:269 canvas capture', capture(3), 0, 17, None),
 ('write.lsrk:269 canvas name', capture(3,name='X'), 57, None, None),
 ('write.lsrk:270 canvas path', capture(3,payload='X'), 57, None, None),
 ('write.lsrk:272 canvas media', capture(3,media='X'), 57, None, None),
 ('write.lsrk:261 media span outside the loan, refused before writing', capture(3,media='OUT'), 57, None, 57<<32),
 ('write.lsrk:320 error text', [2,'X'], 57, None, None),
 ('write.lsrk:320 valid error text', [2,'A'], 0, 2, None),
]
out=['','// Host-contract checks in labi_later and labi_answer (encode mode 7).',
     '// A text span that is not UTF-8 is refused with 57; a name the seam',
     '// grammar refuses becomes a refusal answer (tag 4) before it is written.',
     'fn labi_later_case(f: Slice[u64], want: u64, first: u32) -> bool:',
     '\tfacets no_gc, fuel',
     '\tvar dst: FixedArray[u8, 128]=fixed_new()',
     f'\tlet r=labi_encode(mode: 7,f:,b: {B},edit dst: dst.as_mut_slice())',
     '\tif (r>>32)!=want: return false',
     '\treturn first==256 or as_u32(dst[0])==first',
     '',
     'pub fn test_labi_later_text_fields() -> u32:',
     '\tfacets no_gc, fuel']
for n,(comment,fields,want,first,exact) in enumerate(later_cases,1):
    out.append(f'\t// {comment}')
    out.append(f'\tvar f{n}: FixedArray[u64, {len(fields)}]=fixed_new()')
    for i,v in enumerate(fields):
        out.append(f'\tf{n}[{i}]={SP[v] if isinstance(v,str) else v}')
    out.append(f'\tif not labi_later_case(f: f{n}.as_slice(),want: {want},first: {256 if first is None else first}): return {n}')
    if exact is not None:
        out.append(f'\tvar d{n}: FixedArray[u8, 128]=fixed_new()')
        out.append(f'\tif labi_encode(mode: 7,f: f{n}.as_slice(),b: {B},edit dst: d{n}.as_mut_slice())!={exact}: return {100+n}')
out.append('\treturn 0')
print('\n'.join(out))
