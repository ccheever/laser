"""Read captured tree loans, run the real lexer, CST builder and printer in K."""
from pathlib import Path
import struct
vectors=[l.split('\t') for l in Path('vectors.tsv').read_text().splitlines()]
def literal(b):
    return 'b"'+''.join('\\x%02x'%x for x in b)+'"'
samples=[]
with open('loans.bin','rb') as f:
    while pair:=f.read(8):
        i,n=struct.unpack('<II',pair)
        data=f.read(n)
        assert len(data)==n
        dims=struct.unpack_from('<8I',data)
        tag,s,t=vectors[i]
        assert tag=='format'
        samples.append((i,data,dims,bytes.fromhex(s),bytes.fromhex(t)))
assert len(samples)==len(set(r[1] for r in vectors if r[0]=='format' and not r[2].startswith('!')))
n=max(max(len(s),len(t)) for i,b,d,s,t in samples)+8
nr,nc,np,ne,nb,nv=[max(d[j] for i,b,d,s,t in samples) for j in range(2,8)]
def decl(name,size,width=4):
    print(f'  var {name}: FixedArray[u{width*8},{max(size,1)}]=fixed_new()')
for w in [4,8]:
    print(f'fn cs_fmt_read{w}(data: Slice[u8], start, n: u32, edit dst: Slice[u{8*w}]) -> u32:')
    print("  var at=start\n  for j in 0..<n:")
    rhs='data.read_u32_le(at)' if w==4 else 'as_u64(data.read_u32_le(at))|(as_u64(data.read_u32_le(at+4))<<32)'
    print(f'    dst[j]={rhs}\n    at+={w}\n  return at')
print("fn cs_fmt_doc_test(src, expect, data: Slice[u8], same: u32) -> bool:")
print("  let a=data.read_u32_le(0)\n  let b=data.read_u32_le(4)\n  var at: u32=32")
for j,(name,size,width) in enumerate([('rows',nr,4),('cells',nc,8),('ranges',np,4),('edges',ne,4),('events',nv,4)]):
    print(f'  let n{j}=data.read_u32_le({[8,12,16,20,28][j]})')
    decl(name,size,width)
    print(f'  at=cs_fmt_read{width}(data:, start: at, n: n{j}, edit dst: {name}.as_mut_slice())')
print("  let buf=data.tail(at)")
for name,size in [('work',nr),('stack',2*n),('raw',5*n),('tokens',33*n),('errors',140),('order',6*(n+nv//4)),('nodes',9*(n+nv//4+1)),('ts',24*n+8),('ls',7*n),('ends',nr//4),('head',ne),('other',5*n),('after',33*n)]:
    decl(name,size)
decl('text',4*n,1)
decl('dst',n,1)
fields=', '.join(f'{name}: {name}.as_slice().take(n{i})' for i,name in enumerate(['rows','cells','ranges','edges']))+', buf: buf'
print('  if cs_semantic_eq(a:, b:, '+fields+', edit work: work.as_mut_slice())!=same: return false')
print('''  let result=cs_lex(src:, line: 1, col: 1, source_id: 0, mode: 2, edit raw: raw.as_mut_slice(), edit tokens: tokens.as_mut_slice(), edit errors: errors.as_mut_slice(), edit text: text.as_mut_slice(), edit stack: stack.as_mut_slice())
  if result.status!=0 or result.errors!=0: return false
  let rs=raw.as_slice().take(result.raw_count*5)
  let toks=tokens.as_slice().take(result.count*11)
  let c=cs_build_cst(src:, raw: rs, events: events.as_slice().take(n4), edit stack: stack.as_mut_slice(), edit order: order.as_mut_slice(), edit nodes: nodes.as_mut_slice())
  if c.status!=0: return false''')
print('  let size=cs_fmt_layout(src:, tokens: toks, raw: rs, nodes: nodes.as_slice().take(c.value*9), root: a, '+fields+', edit ts: ts.as_mut_slice(), edit ls: ls.as_mut_slice(), edit work: work.as_mut_slice(), edit ends: ends.as_mut_slice(), edit head: head.as_mut_slice(), edit dst: dst.as_mut_slice().take_mut(expect.len))')
print('''  if size!=expect.len or not cs_matches(data: dst.as_slice(), pos: 0, word: expect): return false
  let second=cs_lex(src: expect, line: 1, col: 1, source_id: 0, mode: 2, edit raw: other.as_mut_slice(), edit tokens: after.as_mut_slice(), edit errors: errors.as_mut_slice(), edit text: text.as_mut_slice(), edit stack: stack.as_mut_slice())
  if second.status!=0 or second.errors!=0: return false
  return cs_fmt_same_tokens(src:, raw: rs, tokens: toks, dst: expect, other: other.as_slice().take(second.raw_count*5), after: after.as_slice().take(second.count*11))''')
for i,b,d,s,t in samples:
    tag,same=vectors[i+1]
    assert tag=='semantic'
    print(f'pub fn test_cs_fmt_layout_{i}() -> bool:\n  return cs_fmt_doc_test(src: {literal(s)}, expect: {literal(t)}, data: {literal(b)}, same: {same})')
seen=set()
for i,row in enumerate(vectors):
    if row[0] not in ('lex','parse','canonical') or row[1] in seen or row[2].startswith('!'):continue
    seen.add(row[1])
    src=bytes.fromhex(row[1])
    print(f'pub fn test_cs_fmt_lexer_{i}() -> bool:')
    m=len(src)+8
    for name,size in [('raw',5*m),('tokens',33*m),('stack',2*m),('errors',140)]:decl(name,size)
    decl('text',4*m,1)
    print(f'  let r=cs_lex(src: {literal(src)}, line: 1, col: 1, source_id: 0, mode: 2, edit raw: raw.as_mut_slice(), edit tokens: tokens.as_mut_slice(), edit errors: errors.as_mut_slice(), edit text: text.as_mut_slice(), edit stack: stack.as_mut_slice())')
    check=' and r.count=='+row[2] if row[0]=='lex' else ''
    print(f'  return r.status==0 and r.errors==0{check}')

# Erase the right document's declaration extents independently. The
# formatter ignores this map even when only one caller supplies it.
for i,b,d,s,t in samples:
    if vectors[i+1][1]!='1':continue
    row_data=32
    cells=row_data+4*d[2]
    ranges=cells+8*d[3]
    def field(row,offset):
        start,=struct.unpack_from('<I',b,row_data+16*row+8)
        return struct.unpack_from('<Q',b,cells+8*(start+offset))[0]
    extents=field(field(d[1],0),0)
    pos=ranges+8*extents
    start,end=struct.unpack_from('<II',b,pos)
    if start==end:continue
    erased=bytearray(b)
    struct.pack_into('<I',erased,pos+4,start)
    print(f'pub fn test_cs_fmt_layout_metadata() -> bool:\n  return cs_fmt_doc_test(src: {literal(s)}, expect: {literal(t)}, data: {literal(erased)}, same: 1)')
    break
else:raise ValueError('expected a nonempty declaration extent')
