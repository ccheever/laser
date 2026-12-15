"""Private transport limits exercised against real Rust projections."""
import struct

def word(data,at):
    return struct.unpack_from('<I',data,at)[0]

def change(data,at,x):
    return data[:at]+struct.pack('<I',x)+data[at+4:]

def tests(raw,lit):
    chosen={}
    for line in raw.splitlines():
        op,d,e=line.split('\t')
        if e!='-' and (op not in chosen or len(d)<len(chosen[op][0])):
            chosen[op]=(d,e)
    # A truncated ternary has no condition. The private class reader must
    # fail closed even though a typed syntax tree cannot have this shape.
    rows=b''.join(struct.pack('<12I',kind,stop,0,144,0,i,0,0,0,0,0,0)
                  for i,(kind,stop) in enumerate([(0,3),(34,2),(32,3)]))
    src=f"""
pub fn test_cl_wl_membership() -> bool:
  facets no_gc, fuel
  if cl_wl_one(s: b"", words: b"", fold: false): return false
  return cl_wl_one(s: b"word", words: b"word", fold: false)

pub fn test_cl_wl_ternary() -> bool:
  facets no_gc, fuel
  let d={lit(rows.hex())}
  var styles: Arena[u32]=arena_new(0)
  if not styles.push(1): return false
  return cl_wl_class_holds(d:, i: 1, styles:)

pub fn test_cl_wl_collision() -> bool:
  facets no_gc, fuel
  let d={lit(rows.hex())}
  var seen: Arena[ClWlKey]=arena_new(0)
  if cl_wl_mark(d:, i: 1, name: 0, code: 8, edit seen:)!=0: return false
  if cl_wl_mark(d:, i: 2, name: 0, code: 8, edit seen:)!=0: return false
  if cl_wl_mark(d:, i: 1, name: 0, code: 9, edit seen:)!=0: return false
  if cl_wl_mark(d:, i: 1, name: 0, code: 8, edit seen:)!=1: return false
  return cl_wl_mark(d:, i: 2, name: 0, code: 8, edit seen:)==1
"""
    for op,(d,e) in chosen.items():
        expected=bytes.fromhex(e)
        size=len(expected)
        if int(op)<13:
            at=0
            while at<len(expected):
                size+=4  # K adds a span occurrence to each diagnostic.
                at+=word(expected,at)
            assert at==len(expected)
        src+=f"""
pub fn test_cl_wl_retry_{op}() -> bool:
  facets no_gc, fuel
  var buf: FixedArray[u8, {size+1}]=fixed_new()
  let d={lit(d)}
  buf[{size}]=123
  if cl_warnings_layout(d:, op: {op}, edit o: buf.as_mut_slice().take_mut(0))!=CL_NONE: return false
  if cl_warnings_layout(d:, op: {op}, edit o: buf.as_mut_slice().take_mut({size-1}))!=CL_NONE: return false
  if cl_warnings_layout(d:, op: {op}, edit o: buf.as_mut_slice().take_mut({size}))!={size}: return false
  return buf[{size}]==123 and cl_wl_case(d:, op: {op}, expected: {lit(e)})
"""
    bad=[]
    if '1' in chosen:
        data=bytes.fromhex(chosen['1'][0])
        n=word(data,4)
        bad.extend((op,data) for op in [0,5,12,14,15,16,0xffffffff])
        bad.extend((op,data[:47]) for op in [0,1])
        for offset,value in [(0,1),(4,0),(4,0xffffffff),(8,1),(12,48*n-1),
                             (12,len(data)+1),(16,0xffffffff),(52,1),(52,n+1),(56,1)]:
            bad.append((1,change(data,offset,value)))
        text=word(data,60)
        bad.append((1,data[:text]+b'\xff'+data[text+1:]))
        bad.append((1,data[:-1]))
    if '12' in chosen:
        drag=bytes.fromhex(chosen['12'][0])
        bad.extend((12,change(drag,48,value)) for value in (80,87))
        # Corrupt the first property on the handle of a path with an earlier diagnostic.
        for i in range(32,word(drag,4)):
            if 71<=word(drag,i*48)<=74:
                bad.append((12,change(drag,i*48+40,31)))
                break
        else: raise AssertionError('no projected setter')
    for i,(op,data) in enumerate(bad):
        src+=f"""
pub fn test_cl_wl_bad_{i}() -> bool:
  facets no_gc, fuel
  var bytes: FixedArray[u8, 1]=fixed_new()
  let d={lit(data.hex())}
  if cl_warnings_layout(d:, op: {op}, edit o: bytes.as_mut_slice().take_mut(0))!=CL_NONE-1: return false
  return cl_warnings_layout(d:, op: {op}, edit o: bytes.as_mut_slice())==CL_NONE-1
"""
    return src
