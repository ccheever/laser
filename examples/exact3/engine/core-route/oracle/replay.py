def lit(h):
    return 'b"'+''.join('\\x%02x'%b for b in bytes.fromhex(h))+'"'
def replay(lines):
    yield open('oracle/test.lsrk').read()
    for i,row in enumerate(lines):
        op,*args=row.split(' ')
        if op=='plan':
            yield 'const CR_SAMPLE: Slice[u8]='+lit(args[0])+'\n'
        elif op=='url':
            mode,raw,code,value,fix=args
            yield f"""pub fn test_cr_{i}() -> bool:
  return cr_trial(plan: CR_SAMPLE, mode: {mode}, raw: {lit(raw)}, code: {code}, value: {lit(value)}, fix: {lit(fix)})
"""
        elif op=='nav':
            rooted,raw,refusal,value,valid,reads,ids=args
            yield f"""pub fn test_cr_nav_{i}() -> bool:
  var heap: FixedArray[u32,8192]=fixed_new()
  return cr_nav(plan: CR_SAMPLE, raw: {lit(raw)}, rooted: {rooted}, refusal: {lit(refusal)}, value: {lit(value)}, valid: {valid}, reads: {reads}, ids: {lit(ids)}, edit h: heap.as_mut_slice())
"""
        elif op=='integer':
            bits,number=args
            yield f"""pub fn test_cr_num_{i}() -> bool:
  let bits: u64={bits}
  return cr_integer(bits:)=={number}
"""
        elif op=='cache':
            yield f"""pub fn test_cr_cache_{i}() -> bool:
  var calls: u32=0
  for i in 0..<2:
    if cr_cache(record: 1, same: i, spelled: i, action: 1)==0: calls=calls+1
  return calls=={args[0]}
"""
