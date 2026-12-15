"""Misuse and retry checks on real projections with nonempty replies."""
import struct

def tests(raw,lit):
    chosen={}
    for line in raw.splitlines():
        op,d,e=line.split('\t')
        if e!='-' and (op not in chosen or len(d)<len(chosen[op][0])):
            chosen[op]=(d,e)
    src=''
    for op,(d,e) in chosen.items():
        src+=f"""
pub fn test_cl_wl_retry_{op}() -> bool:
  facets no_gc, fuel
  var small: FixedArray[u8, 1]=fixed_new()
  let d={lit(d)}
  if cl_warnings_layout(d:, op: {op}, edit o: small.as_mut_slice().take_mut(0))!=CL_NONE: return false
  return cl_wl_case(d:, op: {op}, expected: {lit(e)})
"""
    if '1' in chosen:
        data=bytes.fromhex(chosen['1'][0])
        src+="""
pub fn test_cl_wl_bad() -> bool:
  facets no_gc, fuel
  var bytes: FixedArray[u8, 1]=fixed_new()
"""
        for op,offset,replacement in [(0,0,b''),(1,4,bytes(4)),(1,56,b'\1'),(1,12,b'\0\0\0\0'),(1,struct.unpack_from('<I',data,60)[0],b'\xff')]:
            edited=data[:offset]+replacement+data[offset+len(replacement):]
            src+=f'  if cl_warnings_layout(d: {lit(edited.hex())}, op: {op}, edit o: bytes.as_mut_slice())!=CL_NONE-1: return false\n'
        src+='  return true\n'
    return src
