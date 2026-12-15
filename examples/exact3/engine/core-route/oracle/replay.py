from pathlib import Path
def lit(h):
    return 'b"'+''.join('\\x%02x'%b for b in bytes.fromhex(h))+'"'
def replay(lines):
    yield open('oracle/test.lsrk').read()
    for i,row in enumerate(lines):
        op,*args=row.split(' ')
        if op=='plan':
            yield 'const CR_SAMPLE: Slice[u8]='+lit(args[0])+'\n'
        elif op=='table':
            label,plan=args
            yield f"const CR_TABLE_{label}: Slice[u8]={lit(plan)}\n"
        elif op=='table_new':
            error='' if args[0]=='.' else args[0]
            yield f"""pub fn test_cr_new_{label}() -> bool:
  return cr_constructor(plan: CR_TABLE_{label}, error: {lit(error)})
"""
        elif op=='table_url':
            mode,raw,code,value,fix=['' if v=='.' else v for v in args]
            yield f"""pub fn test_cr_{label}_{i}() -> bool:
  return cr_trial(plan: CR_TABLE_{label}, mode: {mode}, raw: {lit(raw)}, code: {code}, value: {lit(value)}, fix: {lit(fix)})
"""
        elif op=='audit':
            plan,mode,raw,answer=args
            yield f"""pub fn test_cr_audit_{i}() -> bool:
  return cr_trial(plan: {lit(plan)}, mode: {mode}, raw: {lit(raw)}, code: 0, value: {lit(answer)}, fix: b"")
"""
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
  var slot: FixedArray[u32,3]=fixed_new()
  if cr_cache(tag: 1, same: 0, action: 1, router: 42, edit slot: slot.as_mut_slice())!=2: return false
  for i in 0..<2:
    if cr_cache(tag: 1, same: 1, action: 2, router: 0, edit slot: slot.as_mut_slice())==0:
      calls=calls+1
      if cr_cache(tag: 1, same: 1, action: 3, router: 0, edit slot: slot.as_mut_slice())!=1: return false
  return calls=={args[0]}
"""
    for path in sorted(Path('oracle').glob('*_test.lsrk')):
        yield path.read_text()
