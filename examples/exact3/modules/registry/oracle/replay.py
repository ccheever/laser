import json
from pathlib import Path

def literal(data):
    return 'b"'+''.join(f'\\x{x:02x}' for x in data)+'"'

def cases():
    from traces import test_traces
    yield from test_traces()
    for test in Path('oracle/boundaries.lsrk').read_text().split('@export_abi')[1:]:
        yield ('step' if 'test_retry' in test else 'manifest'),'@export_abi'+test
    yield 'main',Path('oracle/main_tests.lsrk').read_text()
    for line in Path('oracle/cli.txt').read_text().splitlines():
        argc, msg = line.split(' ',1)
        yield 'main',f'''
@export_abi
pub fn test_usage_{argc}() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u8,128]=fixed_new()
	let want=b{msg}
	let n=mr_main(argc: {argc}, finished: false, errors: b"", edit dst: dst.as_mut_slice())
	return n==as_i64(want.len) and dst.as_slice().eq_at(0,want)
'''
    rows=list(map(json.loads,Path('oracle/vectors.jsonl').read_text().splitlines()))
    # Compose list cases from the unmodified schema inputs and Rust declarations.
    from traces import row
    good=[x for x in rows if x[0]=='prepare'][:13]
    schemas=next(bytes.fromhex(x[3]) for x in rows if x[0]=='schemas')
    assert schemas==row(6,b''.join(bytes.fromhex(x[1][0]) for x in good))
    plan=row(6,b''.join(bytes.fromhex(x[3]) for x in good))
    rows.append(['plan',[schemas.hex()],len(plan),plan.hex()])
    for op,args,rc,msg in list(rows):
        if op=='prepare' and rc<0:
            src=row(6,bytes.fromhex(good[0][1][0])+bytes.fromhex(args[0]))
            rows.append(['plan',[src.hex()],rc,msg])
    for i,(op,inputs,status,expected) in enumerate(rows):
        data=[bytes.fromhex(x) for x in inputs]
        want=bytes.fromhex(expected)
        size=max(1,len(want))
        prep=''
        args=''
        if op in ('prepare','plan'):
            size=max(size,2*len(data[0]),512)
            prep=f'''  var work: FixedArray[u8,{size}]=fixed_new()
  var tape: FixedArray[u32,{size}]=fixed_new()
'''
            args=f's: {literal(data[0])}, edit work: work.as_mut_slice(), edit tape: tape.as_mut_slice(), '
        if op in ('encode','decode'):
            size=max(len(data[1])*3+64,size)
            args=f'kind: {data[0][0]}, '
            if op=='decode':
                prep=f'  var work: FixedArray[u8,{size}]=fixed_new()\n'
                args+=f'text: {literal(data[1])}, edit work: work.as_mut_slice(), '
            else: args+=f's: {literal(data[1])}, '
        if op=='support': size+=262144
        if op=='sanitize':
            prep='  var a: FixedArray[u8,4096]=fixed_new()\n  var b: FixedArray[u8,4096]=fixed_new()\n'
            args=''.join(f'{key}: {literal(value)}, ' for key,value in zip(['s','root','host','user'],data))
            args+='edit first: a.as_mut_slice(), edit second: b.as_mut_slice(), '
        if op in ('tier','wave'): args=f'i: {data[0][0]}, '
        if op=='manifest': args=f'version: {literal(data[0])}, digest: {literal(data[1])}, '
        yield op,f'''@export_abi
pub fn test_{op}_{i}() -> bool:
  facets no_gc, fuel
{prep}  var dst: FixedArray[u8,{size}]=fixed_new()
  let result=mr_{op}({args}edit dst: dst.as_mut_slice())
  if result!={status}: return false
  return dst.as_slice().eq_at(0,{literal(want)})
'''

def generate(path, body):
    text='\n'.join(case for op,case in cases()).expandtabs(2)
    path.write_text(body+'\n'+text)

if __name__=='__main__':
    import join,sys
    generate(Path(sys.argv[1]),join.join()[0])
