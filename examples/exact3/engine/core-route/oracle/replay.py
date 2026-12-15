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
