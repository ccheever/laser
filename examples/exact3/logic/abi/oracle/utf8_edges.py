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
